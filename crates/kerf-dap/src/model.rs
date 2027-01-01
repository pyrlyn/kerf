// Copyright (c) 2026 Ivan Tugay
// SPDX-License-Identifier: GPL-3.0-or-later OR LicenseRef-kerf-Royalty-Free
// Licensed under GPL-3.0 or later, or under the royalty-free licence in LICENSE-ROYALTY-FREE.md

//! What the debugger screen shows.

use serde_json::Value;

use crate::wire::{flag, line, text};

/// How the program comes under the debugger. The arguments are the adapter's
/// own (`program`, `pid` and so on) and go to it as they are.
#[derive(Debug, Clone, PartialEq)]
pub enum Start {
    /// The adapter starts the program.
    Launch(Value),
    /// The adapter joins a running program.
    Attach(Value),
}

/// What the program does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    /// The adapter is getting ready.
    Starting,
    /// The program runs.
    Running,
    /// The program is stopped and can be looked at.
    Stopped(Stop),
    /// The session is over.
    Ended,
}

impl State {
    pub(crate) fn name(&self) -> &'static str {
        match self {
            Self::Starting => "starting",
            Self::Running => "running",
            Self::Stopped(_) => "stopped",
            Self::Ended => "ended",
        }
    }
}

/// Why and where the program stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stop {
    /// The protocol's word: `breakpoint`, `step`, `exception`, `pause` and others.
    pub reason: String,
    /// More about it, such as an exception's text. May be empty.
    pub detail: String,
    /// The thread whose stack is shown; `None` until the adapter has named one.
    pub thread: Option<i64>,
}

/// One step of the stopped thread.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// To the next line, over a call.
    Over,
    /// Into the call.
    Into,
    /// Out of the current function.
    Out,
}

impl Step {
    pub(crate) fn command(self) -> &'static str {
        match self {
            Self::Over => "next",
            Self::Into => "stepIn",
            Self::Out => "stepOut",
        }
    }
}

/// A breakpoint on a line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Breakpoint {
    /// The line the user chose, 1-based.
    pub line: u32,
    /// Whether the adapter could place it.
    pub verified: bool,
    /// The line it was placed on, when that is another one.
    pub moved_to: Option<u32>,
    /// Why it could not be placed. May be empty.
    pub message: String,
    pub(crate) id: Option<i64>,
}

impl Breakpoint {
    pub(crate) fn new(line: u32) -> Self {
        Self {
            line,
            verified: false,
            moved_to: None,
            message: String::new(),
            id: None,
        }
    }

    pub(crate) fn update(&mut self, answer: &Value, cap: usize) {
        self.id = answer["id"].as_i64().or(self.id);
        self.verified = flag(&answer["verified"]);
        self.moved_to = line(&answer["line"]).filter(|at| *at != self.line);
        self.message = text(&answer["message"], cap);
    }
}

/// A thread of the program.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thread {
    /// The adapter's number.
    pub id: i64,
    /// Empty until the next stop for a thread that has just started.
    pub name: String,
}

/// One call of the stack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// The adapter's number, valid at this stop only.
    pub id: i64,
    /// The function.
    pub name: String,
    /// The source file, when there is one on disk. It comes from the adapter:
    /// check it against the workspace before opening it.
    pub path: Option<String>,
    /// The line being executed, 1-based.
    pub line: Option<u32>,
}

/// A group of variables, such as locals or registers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scope {
    /// Its name.
    pub name: String,
    /// For `Session::expand` and `Session::children`.
    pub reference: i64,
    /// Slow to fetch, so it waits for the user to open it.
    pub expensive: bool,
}

/// A variable or a part of one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Variable {
    /// Its name.
    pub name: String,
    /// Its value as text.
    pub value: String,
    /// Its type. May be empty.
    pub kind: String,
    /// For `Session::expand` and `Session::children`; 0 when there is nothing inside.
    pub reference: i64,
}
