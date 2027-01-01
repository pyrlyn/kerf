// Copyright (c) 2026 Ivan Tugay
// SPDX-License-Identifier: GPL-3.0-or-later OR LicenseRef-kerf-Royalty-Free
// Licensed under GPL-3.0 or later, or under the royalty-free licence in LICENSE-ROYALTY-FREE.md

//! Kerf's debugger model: one Debug Adapter Protocol session as a state
//! machine, without a process, a thread or a clock. The owner feeds it the
//! adapter's messages with [`Session::receive`] and sends what
//! [`Session::outgoing`] hands out; the debugger screen reads the state.
//!
//! Starting the adapter is not here: that needs the Workspace Trust and grant
//! checks of `docs/architecture.md` §5.1 and belongs to `kerf-process`. The
//! adapter is untrusted, so everything it can grow is capped by [`Limits`],
//! and its requests to start a process are refused.

// Tests assert with `expect`/`unwrap`; the deny list is for shipped code.
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used, clippy::panic))]

mod model;
mod wire;

use std::collections::{BTreeMap, VecDeque};

pub use model::{Breakpoint, Frame, Scope, Start, State, Step, Stop, Thread, Variable};
use serde_json::{Value, json};
use wire::{array, flag, int, line, text};

/// Caps for one session. Message size and the inbound queue are the transport's
/// (`docs/architecture.md` §5.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Requests without an answer yet. Calls from the screen may take half of
    /// them; the rest is for what a stop has to fetch.
    pub in_flight: usize,
    /// Messages waiting to be sent.
    pub queued: usize,
    /// Threads kept.
    pub threads: usize,
    /// Frames asked for and kept of one call stack.
    pub frames: usize,
    /// Variables kept at one stop, over everything expanded.
    pub variables: usize,
    /// Breakpoints in one file.
    pub breakpoints: usize,
    /// Bytes kept of one name, value or message.
    pub text: usize,
    /// Last bytes kept of the program's output.
    pub output: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            in_flight: 64,
            queued: 256,
            threads: 1024,
            frames: 200,
            variables: 10_000,
            breakpoints: 1000,
            text: 1 << 10,
            output: 64 << 10,
        }
    }
}

/// Why a call was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Error {
    /// Too many requests without an answer, or messages waiting to be sent.
    /// From [`Session::receive`] it means that the adapter floods the session:
    /// end it.
    #[error("the debug adapter is busy")]
    Busy,
    /// The program is not stopped, or the session has ended.
    #[error("not possible while the program is {0}")]
    WrongState(&'static str),
    /// A thread, frame or variable that is not on the screen at this stop.
    #[error("no such thread, frame or variable at this stop")]
    Unknown,
    /// More breakpoints in one file than [`Limits::breakpoints`].
    #[error("more than {0} breakpoints in one file")]
    TooManyBreakpoints(usize),
    /// The adapter sent something that is not a DAP message.
    #[error("protocol: {0}")]
    Protocol(&'static str),
}

/// What an answer is for. Data of a stop carries the stop's number, so that an
/// answer that comes after the program moved on is dropped.
#[derive(Debug, Clone)]
enum Asked {
    Initialize,
    Start,
    Breakpoints(String),
    Threads,
    Stack { stop: u64 },
    Scopes { stop: u64, frame: i64 },
    Variables { stop: u64, reference: i64 },
    Resume { stop: u64, was: Stop },
    Disconnect,
    Other,
}

#[derive(Debug, Default)]
struct FileBreakpoints {
    list: Vec<Breakpoint>,
    /// The request whose answer describes `list`.
    asked: Option<u64>,
}

/// One debug session.
#[derive(Debug)]
pub struct Session {
    limits: Limits,
    start: Start,
    state: State,
    next_seq: u64,
    queue: VecDeque<Value>,
    asked: BTreeMap<u64, Asked>,
    /// `initialized` has come: the adapter takes breakpoints.
    configurable: bool,
    configuration_done: bool,
    can_end_program: bool,
    disconnecting: bool,
    files: BTreeMap<String, FileBreakpoints>,
    threads: Vec<Thread>,
    /// Counts stops and resumes.
    stop: u64,
    frames: Vec<Frame>,
    frame: Option<i64>,
    scopes: Vec<Scope>,
    variables: BTreeMap<i64, Vec<Variable>>,
    kept_variables: usize,
    output: VecDeque<u8>,
    exit_code: Option<i64>,
    notice: Option<String>,
}

impl Session {
    /// A session for the adapter named `adapter` in the plugin's manifest. Its
    /// first message waits in [`Session::outgoing`].
    #[must_use]
    pub fn new(adapter: &str, start: Start, limits: Limits) -> Self {
        let mut session = Self {
            limits,
            start,
            state: State::Starting,
            next_seq: 1,
            queue: VecDeque::new(),
            asked: BTreeMap::new(),
            configurable: false,
            configuration_done: false,
            can_end_program: false,
            disconnecting: false,
            files: BTreeMap::new(),
            threads: Vec::new(),
            stop: 0,
            frames: Vec::new(),
            frame: None,
            scopes: Vec::new(),
            variables: BTreeMap::new(),
            kept_variables: 0,
            output: VecDeque::new(),
            exit_code: None,
            notice: None,
        };
        let arguments = json!({
            "clientID": "kerf",
            "adapterID": adapter,
            "linesStartAt1": true,
            "columnsStartAt1": true,
            "pathFormat": "path",
            "supportsVariableType": true,
            "supportsRunInTerminalRequest": false,
        });
        session.push("initialize", arguments, Asked::Initialize);
        session
    }

    /// The next message for the adapter.
    pub fn outgoing(&mut self) -> Option<Value> {
        self.queue.pop_front()
    }

    /// Takes one message of the adapter.
    ///
    /// # Errors
    ///
    /// [`Error::Protocol`] or [`Error::Busy`]: the adapter breaks the protocol
    /// or floods the session, so its owner should stop it.
    pub fn receive(&mut self, message: &Value) -> Result<(), Error> {
        if self.state == State::Ended {
            return Ok(());
        }
        if self.disconnecting {
            return self.receive_last(message);
        }
        match message["type"].as_str() {
            Some("response") => self.response(message),
            Some("event") => self.event(
                message["event"].as_str().unwrap_or_default(),
                &message["body"],
            ),
            Some("request") => self.refuse(message),
            _ => Err(Error::Protocol("a message without a known type")),
        }
    }

    /// While the session is ending only its end and the program's last words count.
    fn receive_last(&mut self, message: &Value) -> Result<(), Error> {
        let asked = message["request_seq"]
            .as_u64()
            .and_then(|seq| self.asked.remove(&seq));
        if matches!(asked, Some(Asked::Disconnect)) {
            self.end();
        } else if matches!(message["event"].as_str(), Some("output" | "exited")) {
            return self.event(
                message["event"].as_str().unwrap_or_default(),
                &message["body"],
            );
        }
        Ok(())
    }

    /// The adapter's output has closed: the session is over.
    pub fn closed(&mut self) {
        self.end();
    }

    /// Replaces the breakpoints of the file at `path` with the 1-based `lines`.
    /// Works at any time; before the adapter is ready they are only kept.
    ///
    /// # Errors
    ///
    /// [`Error::TooManyBreakpoints`], or [`Error::Busy`]; nothing changes then.
    pub fn set_breakpoints(&mut self, path: &str, lines: &[u32]) -> Result<(), Error> {
        let mut lines = lines.to_vec();
        lines.sort_unstable();
        lines.dedup();
        if lines.len() > self.limits.breakpoints {
            return Err(Error::TooManyBreakpoints(self.limits.breakpoints));
        }
        let live = self.configurable && self.state != State::Ended;
        if live {
            self.room()?;
        }
        let file = self.files.entry(path.to_owned()).or_default();
        let known = std::mem::take(&mut file.list);
        // A line that stays keeps its state until the adapter answers.
        let keep = |line| known.iter().find(|b| b.line == line).cloned();
        file.list = lines
            .into_iter()
            .map(|line| keep(line).unwrap_or_else(|| Breakpoint::new(line)))
            .collect();
        file.asked = None;
        if live {
            self.push_breakpoints(path);
        }
        // A file without breakpoints has to be told once, not remembered.
        if self.files.get(path).is_some_and(|f| f.list.is_empty()) {
            self.files.remove(path);
        }
        Ok(())
    }

    /// Lets the program run on.
    ///
    /// # Errors
    ///
    /// [`Error::WrongState`] unless it is stopped, or [`Error::Busy`].
    pub fn resume(&mut self) -> Result<(), Error> {
        self.go("continue")
    }

    /// Runs the stopped thread to the next line, into the call or out of it.
    ///
    /// # Errors
    ///
    /// As [`Session::resume`].
    pub fn step(&mut self, step: Step) -> Result<(), Error> {
        self.go(step.command())
    }

    /// Asks the adapter to stop the running program.
    ///
    /// # Errors
    ///
    /// [`Error::WrongState`] unless it runs, or [`Error::Busy`].
    pub fn pause(&mut self) -> Result<(), Error> {
        if self.state != State::Running {
            return Err(Error::WrongState(self.state.name()));
        }
        self.room()?;
        // The protocol wants a thread; any one stops the program in most adapters.
        let thread = self.threads.first().map_or(1, |t| t.id);
        self.ask("pause", json!({"threadId": thread}), Asked::Other)
    }

    /// Ends the session: a launched program is ended too, one that was attached
    /// to runs on. The state becomes [`State::Ended`] with the adapter's answer
    /// or [`Session::closed`]; the time limit for that is the owner's.
    pub fn stop(&mut self) {
        if self.state == State::Ended || self.disconnecting {
            return;
        }
        self.disconnecting = true;
        let mut arguments = json!({"restart": false});
        if self.can_end_program {
            arguments["terminateDebuggee"] = json!(matches!(self.start, Start::Launch(_)));
        }
        // Sent even when the queue is full: it is the last message.
        self.push("disconnect", arguments, Asked::Disconnect);
    }

    /// Shows the call stack of another thread.
    ///
    /// # Errors
    ///
    /// [`Error::WrongState`] unless stopped, [`Error::Unknown`] or [`Error::Busy`].
    pub fn select_thread(&mut self, thread: i64) -> Result<(), Error> {
        let State::Stopped(stop) = &self.state else {
            return Err(Error::WrongState(self.state.name()));
        };
        if !self.threads.iter().any(|t| t.id == thread) {
            return Err(Error::Unknown);
        }
        let stop = Stop {
            thread: Some(thread),
            ..stop.clone()
        };
        self.room()?;
        self.forget_stop();
        self.state = State::Stopped(stop);
        self.ask_stack(thread)
    }

    /// Shows the variables of a frame of the current call stack.
    ///
    /// # Errors
    ///
    /// [`Error::Unknown`] or [`Error::Busy`].
    pub fn select_frame(&mut self, frame: i64) -> Result<(), Error> {
        if !self.frames.iter().any(|f| f.id == frame) {
            return Err(Error::Unknown);
        }
        self.room()?;
        self.show_frame(frame)
    }

    fn show_frame(&mut self, frame: i64) -> Result<(), Error> {
        self.forget_variables();
        self.frame = Some(frame);
        let asked = Asked::Scopes {
            stop: self.stop,
            frame,
        };
        self.ask("scopes", json!({"frameId": frame}), asked)
    }

    /// Fetches what is inside a scope or a variable; [`Session::children`] has it
    /// once the adapter answered.
    ///
    /// # Errors
    ///
    /// [`Error::Unknown`] for a reference not shown at this stop, or [`Error::Busy`].
    pub fn expand(&mut self, reference: i64) -> Result<(), Error> {
        let shown = reference > 0
            && (self.scopes.iter().any(|s| s.reference == reference)
                || self
                    .variables
                    .values()
                    .flatten()
                    .any(|v| v.reference == reference));
        if !shown {
            return Err(Error::Unknown);
        }
        if self.variables.contains_key(&reference) {
            return Ok(());
        }
        self.room()?;
        self.fetch_variables(reference)
    }

    fn fetch_variables(&mut self, reference: i64) -> Result<(), Error> {
        let asked = Asked::Variables {
            stop: self.stop,
            reference,
        };
        self.ask("variables", json!({"variablesReference": reference}), asked)
    }

    /// What the program does.
    #[must_use]
    pub fn state(&self) -> &State {
        &self.state
    }

    /// The breakpoints of a file, by line.
    #[must_use]
    pub fn breakpoints(&self, path: &str) -> &[Breakpoint] {
        self.files.get(path).map_or(&[], |f| &f.list)
    }

    /// The program's threads.
    #[must_use]
    pub fn threads(&self) -> &[Thread] {
        &self.threads
    }

    /// The call stack of the stopped thread, innermost frame first.
    #[must_use]
    pub fn frames(&self) -> &[Frame] {
        &self.frames
    }

    /// The frame whose variables are shown.
    #[must_use]
    pub fn frame(&self) -> Option<&Frame> {
        self.frames.iter().find(|f| Some(f.id) == self.frame)
    }

    /// The groups of variables of the selected frame.
    #[must_use]
    pub fn scopes(&self) -> &[Scope] {
        &self.scopes
    }

    /// What is inside a scope or variable, or `None` before [`Session::expand`]
    /// has brought it.
    #[must_use]
    pub fn children(&self, reference: i64) -> Option<&[Variable]> {
        self.variables.get(&reference).map(Vec::as_slice)
    }

    /// The last [`Limits::output`] bytes the program wrote.
    #[must_use]
    pub fn output(&self) -> String {
        let bytes: Vec<u8> = self.output.iter().copied().collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    /// How the program ended, when the adapter said so.
    #[must_use]
    pub fn exit_code(&self) -> Option<i64> {
        self.exit_code
    }

    /// Takes the last failure the adapter reported, in its words.
    pub fn take_notice(&mut self) -> Option<String> {
        self.notice.take()
    }

    /// Whether a call from the screen may send something.
    fn room(&self) -> Result<(), Error> {
        if self.disconnecting || self.state == State::Ended {
            return Err(Error::WrongState(State::Ended.name()));
        }
        self.below(self.limits.in_flight / 2)
    }

    fn below(&self, in_flight: usize) -> Result<(), Error> {
        if self.asked.len() >= in_flight || self.queue.len() >= self.limits.queued {
            return Err(Error::Busy);
        }
        Ok(())
    }

    fn ask(&mut self, command: &str, arguments: Value, asked: Asked) -> Result<(), Error> {
        self.below(self.limits.in_flight)?;
        self.push(command, arguments, asked);
        Ok(())
    }

    fn push(&mut self, command: &str, arguments: Value, asked: Asked) -> u64 {
        let seq = self.take_seq();
        self.asked.insert(seq, asked);
        self.queue.push_back(json!({
            "seq": seq, "type": "request", "command": command, "arguments": arguments,
        }));
        seq
    }

    fn take_seq(&mut self) -> u64 {
        let seq = self.next_seq;
        self.next_seq += 1;
        seq
    }

    /// `runInTerminal` and `startDebugging` would start processes past the trust
    /// and grant checks, so every request of the adapter is refused.
    fn refuse(&mut self, request: &Value) -> Result<(), Error> {
        if self.queue.len() >= self.limits.queued {
            return Err(Error::Busy);
        }
        let seq = self.take_seq();
        self.queue.push_back(json!({
            "seq": seq,
            "type": "response",
            "request_seq": request["seq"].as_i64().unwrap_or_default(),
            "success": false,
            "command": text(&request["command"], self.limits.text),
            "message": "not supported",
        }));
        Ok(())
    }

    fn go(&mut self, command: &str) -> Result<(), Error> {
        let State::Stopped(was) = &self.state else {
            return Err(Error::WrongState(self.state.name()));
        };
        let was = was.clone();
        let Some(thread) = was.thread else {
            return Err(Error::Unknown);
        };
        self.room()?;
        self.forget_stop();
        self.state = State::Running;
        let asked = Asked::Resume {
            stop: self.stop,
            was,
        };
        self.ask(command, json!({"threadId": thread}), asked)
    }

    fn response(&mut self, message: &Value) -> Result<(), Error> {
        let seq = message["request_seq"].as_u64();
        // An answer to nothing that was asked says nothing.
        let Some(asked) = seq.and_then(|seq| self.asked.remove(&seq)) else {
            return Ok(());
        };
        let body = &message["body"];
        if message["success"] != json!(true) {
            return self.failed(asked, message);
        }
        match asked {
            Asked::Initialize => {
                self.configuration_done = flag(&body["supportsConfigurationDoneRequest"]);
                self.can_end_program = flag(&body["supportTerminateDebuggee"]);
                let (command, arguments) = match &self.start {
                    Start::Launch(arguments) => ("launch", arguments.clone()),
                    Start::Attach(arguments) => ("attach", arguments.clone()),
                };
                self.ask(command, arguments, Asked::Start)?;
            }
            Asked::Start => {
                if self.state == State::Starting {
                    self.state = State::Running;
                }
            }
            Asked::Breakpoints(path) => self.placed(&path, seq, body),
            Asked::Threads => self.take_threads(body)?,
            Asked::Stack { stop } if stop == self.stop => self.take_stack(body)?,
            Asked::Scopes { stop, frame } if stop == self.stop && self.frame == Some(frame) => {
                self.take_scopes(body)?;
            }
            Asked::Variables { stop, reference } if stop == self.stop => {
                self.take_variables(reference, body);
            }
            _ => {}
        }
        Ok(())
    }

    fn failed(&mut self, asked: Asked, message: &Value) -> Result<(), Error> {
        let detail = &message["body"]["error"]["format"];
        let said = if detail.is_string() {
            detail
        } else {
            &message["message"]
        };
        self.notice = Some(text(said, self.limits.text));
        match asked {
            Asked::Initialize | Asked::Start => self.stop(),
            // The program never moved: show the stop again.
            Asked::Resume { stop, was } if stop == self.stop && self.state == State::Running => {
                return self.stopped(was);
            }
            _ => {}
        }
        Ok(())
    }

    fn event(&mut self, name: &str, body: &Value) -> Result<(), Error> {
        match name {
            "initialized" if !self.configurable => {
                self.configurable = true;
                let paths: Vec<String> = self.files.keys().cloned().collect();
                for path in paths {
                    // The user's files, not the adapter's doing, so past the in-flight cap.
                    self.push_breakpoints(&path);
                }
                if self.configuration_done {
                    self.push("configurationDone", json!({}), Asked::Other);
                }
            }
            "stopped" => {
                return self.stopped(Stop {
                    reason: text(&body["reason"], self.limits.text),
                    detail: text(&body["text"], self.limits.text),
                    thread: body["threadId"].as_i64(),
                });
            }
            "continued" => self.continued(body),
            "thread" => self.thread_changed(body),
            "breakpoint" => self.breakpoint_changed(&body["breakpoint"]),
            "output" => {
                // Telemetry is for the adapter's maker, not for the user.
                if body["category"] != json!("telemetry") {
                    let written = body["output"].as_str().unwrap_or_default().as_bytes();
                    let tail = &written[written.len().saturating_sub(self.limits.output)..];
                    self.output.extend(tail);
                    let over = self.output.len().saturating_sub(self.limits.output);
                    self.output.drain(..over);
                }
            }
            "exited" => self.exit_code = body["exitCode"].as_i64(),
            "terminated" => self.stop(),
            _ => {}
        }
        Ok(())
    }

    fn stopped(&mut self, stop: Stop) -> Result<(), Error> {
        self.forget_stop();
        let thread = stop.thread;
        self.state = State::Stopped(stop);
        self.ask("threads", json!({}), Asked::Threads)?;
        thread.map_or(Ok(()), |thread| self.ask_stack(thread))
    }

    fn continued(&mut self, body: &Value) {
        let State::Stopped(stop) = &self.state else {
            return;
        };
        let other = stop.thread.is_some() && body["threadId"].as_i64() != stop.thread;
        if other && body["allThreadsContinued"] == json!(false) {
            return;
        }
        self.forget_stop();
        self.state = State::Running;
    }

    fn ask_stack(&mut self, thread: i64) -> Result<(), Error> {
        let arguments = json!({"threadId": thread, "startFrame": 0, "levels": self.limits.frames});
        self.ask("stackTrace", arguments, Asked::Stack { stop: self.stop })
    }

    fn take_threads(&mut self, body: &Value) -> Result<(), Error> {
        let cap = self.limits.text;
        let threads = array(&body["threads"]).iter().take(self.limits.threads);
        self.threads = threads
            .filter_map(|t| {
                Some(Thread {
                    id: t["id"].as_i64()?,
                    name: text(&t["name"], cap),
                })
            })
            .collect();
        // A stop that names no thread shows the first one.
        let first = self.threads.first().map(|t| t.id);
        if let (State::Stopped(stop @ Stop { thread: None, .. }), Some(first)) =
            (&mut self.state, first)
        {
            stop.thread = Some(first);
            return self.ask_stack(first);
        }
        Ok(())
    }

    fn take_stack(&mut self, body: &Value) -> Result<(), Error> {
        let cap = self.limits.text;
        let frames = array(&body["stackFrames"]).iter().take(self.limits.frames);
        self.frames = frames
            .filter_map(|f| {
                Some(Frame {
                    id: f["id"].as_i64()?,
                    name: text(&f["name"], cap),
                    path: f["source"]["path"]
                        .as_str()
                        .map(|_| text(&f["source"]["path"], cap)),
                    line: line(&f["line"]),
                })
            })
            .collect();
        // The innermost frame with a source is where the user's code is.
        let with_source = self
            .frames
            .iter()
            .find(|f| f.path.is_some() && f.line.is_some());
        match with_source.or(self.frames.first()).map(|f| f.id) {
            Some(frame) => self.show_frame(frame),
            None => Ok(()),
        }
    }

    fn take_scopes(&mut self, body: &Value) -> Result<(), Error> {
        let cap = self.limits.text;
        let scopes = array(&body["scopes"]).iter().take(self.limits.threads);
        self.scopes = scopes
            .map(|s| Scope {
                name: text(&s["name"], cap),
                reference: int(&s["variablesReference"]),
                expensive: flag(&s["expensive"]),
            })
            .collect();
        match self
            .scopes
            .iter()
            .find(|s| !s.expensive && s.reference > 0)
            .map(|s| s.reference)
        {
            Some(reference) => self.fetch_variables(reference),
            None => Ok(()),
        }
    }

    fn take_variables(&mut self, reference: i64, body: &Value) {
        let cap = self.limits.text;
        let left = self.limits.variables - self.kept_variables;
        let variables: Vec<Variable> = array(&body["variables"])
            .iter()
            .take(left)
            .map(|v| Variable {
                name: text(&v["name"], cap),
                value: text(&v["value"], cap),
                kind: text(&v["type"], cap),
                reference: int(&v["variablesReference"]),
            })
            .collect();
        self.kept_variables += variables.len();
        // A second answer for the same place must not count twice.
        if let Some(old) = self.variables.insert(reference, variables) {
            self.kept_variables -= old.len();
        }
    }

    fn thread_changed(&mut self, body: &Value) {
        let Some(id) = body["threadId"].as_i64() else {
            return;
        };
        let known = self.threads.iter().position(|t| t.id == id);
        match (body["reason"].as_str(), known) {
            (Some("exited"), Some(at)) => drop(self.threads.remove(at)),
            // Its name comes with the next stop.
            (Some("started"), None) if self.threads.len() < self.limits.threads => {
                self.threads.push(Thread {
                    id,
                    name: String::new(),
                });
            }
            _ => {}
        }
    }

    fn push_breakpoints(&mut self, path: &str) {
        let lines: Vec<Value> = self
            .breakpoints(path)
            .iter()
            .map(|b| json!({"line": b.line}))
            .collect();
        let arguments = json!({"source": {"path": path}, "breakpoints": lines});
        let seq = self.push(
            "setBreakpoints",
            arguments,
            Asked::Breakpoints(path.to_owned()),
        );
        if let Some(file) = self.files.get_mut(path) {
            file.asked = Some(seq);
        }
    }

    /// The answer lists the breakpoints in the order they were sent.
    fn placed(&mut self, path: &str, seq: Option<u64>, body: &Value) {
        let cap = self.limits.text;
        let Some(file) = self.files.get_mut(path).filter(|f| f.asked == seq) else {
            return;
        };
        for (breakpoint, answer) in file.list.iter_mut().zip(array(&body["breakpoints"])) {
            breakpoint.update(answer, cap);
        }
    }

    fn breakpoint_changed(&mut self, answer: &Value) {
        let cap = self.limits.text;
        let id = answer["id"].as_i64();
        let mut all = self.files.values_mut().flat_map(|f| &mut f.list);
        if let Some(breakpoint) = all.find(|b| id.is_some() && b.id == id) {
            breakpoint.update(answer, cap);
        }
    }

    fn forget_variables(&mut self) {
        self.scopes.clear();
        self.variables.clear();
        self.kept_variables = 0;
    }

    /// Frames and variables belong to one stop; their numbers mean nothing after.
    fn forget_stop(&mut self) {
        self.stop += 1;
        self.frames.clear();
        self.frame = None;
        self.forget_variables();
    }

    fn end(&mut self) {
        self.forget_stop();
        self.threads.clear();
        self.asked.clear();
        self.queue.clear();
        for breakpoint in self.files.values_mut().flat_map(|f| &mut f.list) {
            *breakpoint = Breakpoint::new(breakpoint.line);
        }
        self.state = State::Ended;
    }
}
