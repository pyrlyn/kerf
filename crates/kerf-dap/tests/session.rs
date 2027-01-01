// Copyright (c) 2026 Ivan Tugay
// SPDX-License-Identifier: GPL-3.0-or-later OR LicenseRef-kerf-Royalty-Free
// Licensed under GPL-3.0 or later, or under the royalty-free licence in LICENSE-ROYALTY-FREE.md

//! A session against a scripted adapter. Every message crosses the real wire
//! format in both directions.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use kerf_dap::{Error, Limits, Session, Start, State, Step, Stop};
use kerf_lsp::{read_message, write_message};
use serde_json::{Value, json};

const FILE: &str = "/w/main.rs";

fn over_the_wire(message: &Value) -> Value {
    let mut bytes = Vec::new();
    write_message(&mut bytes, message).unwrap();
    read_message(&mut &bytes[..], 4 << 20).unwrap().unwrap()
}

/// Answers like an adapter with two threads, and remembers what it was asked.
#[derive(Default)]
struct Adapter {
    asked: Vec<(String, Value)>,
    /// Commands it stays silent on, whose requests are kept in `held`.
    silent: Vec<&'static str>,
    held: Vec<Value>,
    /// Commands it refuses.
    failing: Vec<&'static str>,
}

fn answer(request: &Value) -> Value {
    let arguments = &request["arguments"];
    let body = match request["command"].as_str().unwrap() {
        "initialize" => {
            json!({"supportsConfigurationDoneRequest": true, "supportTerminateDebuggee": true})
        }
        "setBreakpoints" => {
            let placed = |b: &Value| {
                let line = b["line"].as_i64().unwrap();
                json!({"id": line, "verified": line != 99, "line": if line == 5 { 6 } else { line }})
            };
            let lines = arguments["breakpoints"].as_array().unwrap();
            json!({"breakpoints": lines.iter().map(placed).collect::<Vec<_>>()})
        }
        "threads" => json!({"threads": [{"id": 1, "name": "main"}, {"id": 2, "name": "worker"}]}),
        "stackTrace" => {
            let thread = arguments["threadId"].as_i64().unwrap();
            json!({"stackFrames": [
                {"id": thread * 10, "name": "memcpy", "line": 0},
                {"id": thread * 10 + 1, "name": "run", "line": 7, "source": {"path": FILE}},
            ]})
        }
        "scopes" => json!({"scopes": [
            {"name": "Registers", "variablesReference": 1, "expensive": true},
            {"name": "Locals", "variablesReference": 2},
        ]}),
        "variables" if arguments["variablesReference"] == json!(2) => json!({"variables": [
            {"name": "n", "value": "41", "type": "i32", "variablesReference": 0},
            {"name": "point", "value": "Point", "variablesReference": 3},
        ]}),
        "variables" => json!({"variables": [{"name": "x", "value": "1"}]}),
        _ => json!({}),
    };
    respond(request, true, &body)
}

fn respond(request: &Value, success: bool, body: &Value) -> Value {
    json!({"seq": 1, "type": "response", "request_seq": request["seq"], "success": success,
        "command": request["command"], "message": "no way", "body": body})
}

fn event(name: &str, body: &Value) -> Value {
    json!({"seq": 1, "type": "event", "event": name, "body": body})
}

impl Adapter {
    /// Answers everything the session sends until it has nothing more to say.
    fn serve(&mut self, session: &mut Session) {
        while let Some(message) = session.outgoing() {
            let message = over_the_wire(&message);
            let Some(command) = message["command"]
                .as_str()
                .filter(|_| message["type"] == "request")
            else {
                continue;
            };
            self.asked
                .push((command.to_owned(), message["arguments"].clone()));
            if self.silent.contains(&command) {
                self.held.push(message);
                continue;
            }
            let reply = if self.failing.contains(&command) {
                respond(&message, false, &json!({}))
            } else {
                answer(&message)
            };
            session.receive(&over_the_wire(&reply)).unwrap();
            if command == "launch" || command == "attach" {
                session.receive(&event("initialized", &json!({}))).unwrap();
            }
        }
    }

    fn commands(&mut self) -> Vec<String> {
        self.asked.drain(..).map(|(command, _)| command).collect()
    }

    fn last(&self, command: &str) -> &Value {
        &self.asked.iter().rfind(|(c, _)| c == command).unwrap().1
    }
}

fn launched(adapter: &mut Adapter, limits: Limits) -> Session {
    let mut session = Session::new("lldb", Start::Launch(json!({"program": "/w/app"})), limits);
    adapter.serve(&mut session);
    session
}

fn stop_at(session: &mut Session, adapter: &mut Adapter, thread: i64) {
    let body = json!({"reason": "breakpoint", "threadId": thread});
    session.receive(&event("stopped", &body)).unwrap();
    adapter.serve(session);
}

fn stopped_session() -> (Adapter, Session) {
    let mut adapter = Adapter::default();
    let mut session = launched(&mut adapter, Limits::default());
    stop_at(&mut session, &mut adapter, 1);
    adapter.asked.clear();
    (adapter, session)
}

#[test]
fn breakpoints_set_before_the_start_are_placed_before_the_program_runs() {
    let mut adapter = Adapter::default();
    let mut session = Session::new(
        "lldb",
        Start::Launch(json!({"program": "/w/app"})),
        Limits::default(),
    );
    session.set_breakpoints(FILE, &[99, 5, 3, 5]).unwrap();
    assert_eq!(session.state(), &State::Starting);
    adapter.serve(&mut session);
    assert_eq!(session.state(), &State::Running);
    assert_eq!(adapter.last("launch"), &json!({"program": "/w/app"}));
    assert_eq!(
        adapter.last("setBreakpoints"),
        &json!({"source": {"path": FILE}, "breakpoints": [{"line": 3}, {"line": 5}, {"line": 99}]})
    );
    assert_eq!(
        adapter.commands(),
        [
            "initialize",
            "launch",
            "setBreakpoints",
            "configurationDone"
        ]
    );
    let seen: Vec<_> = session
        .breakpoints(FILE)
        .iter()
        .map(|b| (b.line, b.verified, b.moved_to))
        .collect();
    assert_eq!(
        seen,
        [(3, true, None), (5, true, Some(6)), (99, false, None)]
    );
}

#[test]
fn a_stop_shows_the_stack_and_the_locals_of_the_users_code() {
    let (_, mut session) = stopped_session();
    let State::Stopped(stop) = session.state() else {
        panic!("not stopped")
    };
    assert_eq!((stop.reason.as_str(), stop.thread), ("breakpoint", Some(1)));
    assert_eq!(session.threads().len(), 2);
    assert_eq!(session.frames().len(), 2);
    let frame = session.frame().unwrap();
    assert_eq!((frame.name.as_str(), frame.line), ("run", Some(7)));
    assert_eq!(session.frames()[0].line, None, "line 0 is no line");
    let locals = session.children(2).unwrap();
    assert_eq!(
        (locals[0].name.as_str(), locals[0].value.as_str()),
        ("n", "41")
    );
    assert_eq!(session.children(1), None, "an expensive scope waits");

    session.expand(3).unwrap();
    Adapter::default().serve(&mut session);
    assert_eq!(session.children(3).unwrap()[0].name, "x");
    assert_eq!(session.expand(77), Err(Error::Unknown));
    assert_eq!(session.expand(0), Err(Error::Unknown));
}

#[test]
fn another_thread_and_frame_can_be_looked_at() {
    let (mut adapter, mut session) = stopped_session();
    session.select_thread(2).unwrap();
    adapter.serve(&mut session);
    assert_eq!(session.frame().unwrap().id, 21);
    session.select_frame(20).unwrap();
    assert!(
        session.scopes().is_empty(),
        "the old frame's variables are gone at once"
    );
    adapter.serve(&mut session);
    assert_eq!(adapter.last("scopes"), &json!({"frameId": 20}));
    assert_eq!(session.select_thread(9), Err(Error::Unknown));
    assert_eq!(session.select_frame(11), Err(Error::Unknown));
    session.step(Step::Into).unwrap();
    adapter.serve(&mut session);
    assert_eq!(adapter.last("stepIn"), &json!({"threadId": 2}));
}

#[test]
fn stepping_forgets_the_stop_and_a_late_answer_is_not_shown() {
    let (mut adapter, mut session) = stopped_session();
    adapter.silent = vec!["variables"];
    session.expand(3).unwrap();
    adapter.serve(&mut session);
    session.step(Step::Over).unwrap();
    assert_eq!(session.state(), &State::Running);
    assert!(session.frames().is_empty() && session.children(2).is_none());
    adapter.serve(&mut session);
    let late = answer(&adapter.held[0]);
    session.receive(&late).unwrap();
    assert_eq!(session.children(3), None);
    assert_eq!(session.step(Step::Out), Err(Error::WrongState("running")));
    session.pause().unwrap();
    adapter.serve(&mut session);
    assert_eq!(adapter.last("pause"), &json!({"threadId": 1}));
}

#[test]
fn a_refused_step_shows_the_stop_again() {
    let (mut adapter, mut session) = stopped_session();
    adapter.failing = vec!["continue"];
    session.resume().unwrap();
    adapter.serve(&mut session);
    assert!(matches!(
        session.state(),
        State::Stopped(Stop {
            thread: Some(1),
            ..
        })
    ));
    assert_eq!(session.frame().unwrap().id, 11);
    assert_eq!(session.take_notice().as_deref(), Some("no way"));
    assert_eq!(session.take_notice(), None);
}

#[test]
fn a_program_that_goes_on_by_itself_is_running() {
    let (mut adapter, mut session) = stopped_session();
    let other = json!({"threadId": 2, "allThreadsContinued": false});
    session.receive(&event("continued", &other)).unwrap();
    assert!(matches!(session.state(), State::Stopped(_)));
    session
        .receive(&event("continued", &json!({"threadId": 1})))
        .unwrap();
    assert_eq!(session.state(), &State::Running);
    // A stop without a thread shows the first one.
    session
        .receive(&event("stopped", &json!({"reason": "pause"})))
        .unwrap();
    adapter.serve(&mut session);
    assert_eq!(session.frame().unwrap().id, 11);
}

#[test]
fn breakpoints_can_change_while_the_program_runs() {
    let mut adapter = Adapter::default();
    let mut session = launched(&mut adapter, Limits::default());
    adapter.silent = vec!["setBreakpoints"];
    session.set_breakpoints(FILE, &[3]).unwrap();
    session.set_breakpoints(FILE, &[8]).unwrap();
    adapter.serve(&mut session);
    session.receive(&answer(&adapter.held[0])).unwrap();
    assert!(
        !session.breakpoints(FILE)[0].verified,
        "the answer was for line 3"
    );
    session.receive(&answer(&adapter.held[1])).unwrap();
    assert!(session.breakpoints(FILE)[0].verified);

    let gone = json!({"reason": "changed", "breakpoint": {"id": 8, "verified": false, "message": "unloaded"}});
    session.receive(&event("breakpoint", &gone)).unwrap();
    assert_eq!(session.breakpoints(FILE)[0].message, "unloaded");

    session.set_breakpoints(FILE, &[]).unwrap();
    adapter.serve(&mut session);
    assert_eq!(adapter.last("setBreakpoints")["breakpoints"], json!([]));
    assert!(session.breakpoints(FILE).is_empty());
}

#[test]
fn the_adapter_cannot_start_a_process() {
    let mut session = launched(&mut Adapter::default(), Limits::default());
    let run = json!({"seq": 7, "type": "request", "command": "runInTerminal", "arguments": {"args": ["sh"]}});
    session.receive(&run).unwrap();
    let refusal = session.outgoing().unwrap();
    assert_eq!(
        (&refusal["type"], &refusal["request_seq"]),
        (&json!("response"), &json!(7))
    );
    assert_eq!(refusal["success"], json!(false));
    assert!(session.outgoing().is_none());
}

#[test]
fn stopping_ends_a_launched_program_and_leaves_an_attached_one() {
    for (start, ends) in [
        (Start::Launch(json!({})), true),
        (Start::Attach(json!({"pid": 4})), false),
    ] {
        let mut adapter = Adapter::default();
        let mut session = Session::new("lldb", start, Limits::default());
        adapter.serve(&mut session);
        session.stop();
        session.stop();
        assert_eq!(session.resume(), Err(Error::WrongState("running")));
        adapter.serve(&mut session);
        assert_eq!(adapter.last("disconnect")["terminateDebuggee"], json!(ends));
        assert_eq!(
            adapter
                .commands()
                .iter()
                .filter(|c| *c == "disconnect")
                .count(),
            1
        );
        assert_eq!(session.state(), &State::Ended);
    }
}

#[test]
fn a_session_stopped_while_starting_does_not_start_the_program() {
    let mut adapter = Adapter::default();
    let mut session = Session::new("lldb", Start::Launch(json!({})), Limits::default());
    session.stop();
    adapter.serve(&mut session);
    assert_eq!(adapter.commands(), ["initialize", "disconnect"]);
    assert_eq!(session.state(), &State::Ended);
}

#[test]
fn a_program_that_ends_ends_the_session() {
    let (mut adapter, mut session) = stopped_session();
    session.set_breakpoints(FILE, &[3]).unwrap();
    adapter.serve(&mut session);
    session.receive(&event("terminated", &json!({}))).unwrap();
    session
        .receive(&event("exited", &json!({"exitCode": 3})))
        .unwrap();
    session
        .receive(&event("output", &json!({"output": "bye"})))
        .unwrap();
    adapter.serve(&mut session);
    assert_eq!(session.state(), &State::Ended);
    assert_eq!(
        (session.exit_code(), session.output()),
        (Some(3), "bye".into())
    );
    assert!(
        !session.breakpoints(FILE)[0].verified,
        "kept for the next session"
    );
    assert!(session.threads().is_empty());
    session.set_breakpoints(FILE, &[4]).unwrap();
    assert!(session.outgoing().is_none());
}

#[test]
fn a_program_that_cannot_start_ends_the_session_with_the_reason() {
    let mut adapter = Adapter {
        failing: vec!["launch"],
        ..Adapter::default()
    };
    let mut session = launched(&mut adapter, Limits::default());
    assert_eq!(session.state(), &State::Ended);
    assert_eq!(session.take_notice().as_deref(), Some("no way"));
    let mut session = launched(&mut Adapter::default(), Limits::default());
    session.closed();
    assert_eq!(session.state(), &State::Ended);
}

#[test]
fn everything_the_adapter_sends_is_capped() {
    let limits = Limits {
        in_flight: 8,
        queued: 12,
        threads: 3,
        frames: 2,
        variables: 4,
        breakpoints: 2,
        text: 5,
        output: 10,
    };
    let mut adapter = Adapter {
        silent: vec!["threads", "stackTrace", "variables"],
        ..Adapter::default()
    };
    let mut session = launched(&mut adapter, limits);
    assert_eq!(
        session.set_breakpoints(FILE, &[1, 2, 3]),
        Err(Error::TooManyBreakpoints(2))
    );
    for id in 0..9 {
        session
            .receive(&event(
                "thread",
                &json!({"reason": "started", "threadId": id}),
            ))
            .unwrap();
    }
    assert_eq!(session.threads().len(), 3);

    for _ in 0..5 {
        session
            .receive(&event(
                "output",
                &json!({"category": "stdout", "output": "0123456789abc"}),
            ))
            .unwrap();
    }
    session
        .receive(&event(
            "output",
            &json!({"category": "telemetry", "output": "secret"}),
        ))
        .unwrap();
    assert_eq!(session.output(), "3456789abc");

    stop_at(&mut session, &mut adapter, 1);
    let many = |n: i64| {
        (1..=n)
            .map(|id| json!({"id": id, "name": "длинное", "variablesReference": id}))
            .collect::<Vec<_>>()
    };
    let held = |adapter: &Adapter, command: &str| {
        adapter
            .held
            .iter()
            .rfind(|m| m["command"] == command)
            .unwrap()
            .clone()
    };
    session
        .receive(&respond(
            &held(&adapter, "stackTrace"),
            true,
            &json!({"stackFrames": many(50)}),
        ))
        .unwrap();
    assert_eq!(session.frames().len(), 2);
    assert_eq!(session.frames()[0].name, "дл", "cut at a character");
    adapter.serve(&mut session);
    session
        .receive(&respond(
            &held(&adapter, "variables"),
            true,
            &json!({"variables": many(50)}),
        ))
        .unwrap();
    assert_eq!(session.children(2).unwrap().len(), 4);
    session.expand(3).unwrap();
    adapter.serve(&mut session);
    session
        .receive(&respond(
            &held(&adapter, "variables"),
            true,
            &json!({"variables": many(50)}),
        ))
        .unwrap();
    assert_eq!(
        session.children(3),
        Some(&[][..]),
        "the whole stop shares one cap"
    );

    let flood = (0..50).map(|_| session.receive(&event("stopped", &json!({"threadId": 1}))));
    assert!(flood.into_iter().any(|r| r == Err(Error::Busy)));
    let mut session = launched(&mut Adapter::default(), limits);
    let ask = json!({"type": "request", "command": "startDebugging"});
    let refused = (0..50)
        .filter(|_| session.receive(&ask) == Err(Error::Busy))
        .count();
    assert_eq!(refused, 38);
}

#[test]
fn nonsense_from_the_adapter_does_no_harm() {
    let mut session = launched(&mut Adapter::default(), Limits::default());
    for odd in [
        event("stopped", &json!(null)),
        event("thread", &json!([1])),
        event("breakpoint", &json!({"breakpoint": {"id": null}})),
        event("output", &json!({"output": 4})),
        event("made-up", &json!({})),
        json!({"type": "response", "request_seq": 4000, "success": true}),
        json!({"type": "response"}),
    ] {
        session.receive(&odd).unwrap();
    }
    for odd in [json!(null), json!([]), json!({"type": "x"})] {
        assert!(matches!(session.receive(&odd), Err(Error::Protocol(_))));
    }
}
