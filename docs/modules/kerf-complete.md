---
title: kerf-complete
tags:
  - kerf
  - module
---

# kerf-complete

Local inline completion ([crates/kerf-complete](../../crates/kerf-complete)): the text around the
cursor goes to a fill-in-the-middle HTTP endpoint and the middle comes back as a suggestion. The
endpoint is runa's `/v1/infill`, which takes llama-server's `/infill` fields. Chat and agents are
not here.

## Entry points

- `Context::around` ([src/context.rs](../../crates/kerf-complete/src/context.rs)): the prefix and
  suffix around a cursor in a `kerf_core::TextBuffer`, capped in bytes on character boundaries.
- `Client` ([src/client.rs](../../crates/kerf-complete/src/client.rs)): one blocking request
  through `ureq`.
- `Completer` ([src/completer.rs](../../crates/kerf-complete/src/completer.rs)): the event loop's
  handle. `request` hands work to one worker thread, `poll` reads the answer, and `on_edit` or
  `cancel` drops the request in flight, so a suggestion for stale text is never delivered.

## Configuration

`Config::new(endpoint)` takes the full URL (`http://` or `https://`) and sets these defaults:

| Field | Default |
| --- | --- |
| `timeout` (connect to last body byte) | 5 s |
| `max_reply_bytes` | 64 KiB |
| `max_completion_bytes` | 16 KiB |
| `max_prefix_bytes` | 16 KiB |
| `max_suffix_bytes` | 4 KiB |
| `n_predict` | 128 tokens (at most `MAX_N_PREDICT`, 4,096) |
| `api_key`, `model` | unset; the key is sent as `Authorization: Bearer …` |

The reply is model output and so untrusted: it must be the expected JSON and fit the caps.

## Depends on and used by

Depends on [[kerf-core]]. Tests run against a fake endpoint (`httpmock`). No other crate depends
on it yet.
