# 04 — Async server

Serve a finite stream of requests over bounded Tokio channels, dispatch work
to the existing thread pool, collect ordered responses, and stop cleanly.
Prerequisites: [chapter 04](../../chapters/04-rust-native/README.md) and
[chapter 05](../../chapters/05-concurrency-async/README.md).

From the workspace root:

```sh
cargo +stable run --quiet -p async-server
cargo +stable test -p async-server
```

The demo prints:

```text
7:9
2:16
```

| Requirement | Pattern / original chapter API | Project boundary |
| --- | --- | --- |
| Validate configuration | [Builder, chapter 01](../../chapters/01-creational/03-builder/src/lib.rs) | Local ServerBuilder rejects zero workers/capacity without starting resources |
| Reject invalid lifecycle operations | [State, chapter 03](../../chapters/03-behavioral/04-state/src/lib.rs), [connection state, chapter 04](../../chapters/04-rust-native/01-enum-state-machine/src/lib.rs) | Reuse ConnectionState connect/send checks; RAII resets on exit |
| Process owned work and join workers | [Work queue, chapter 05](../../chapters/05-concurrency-async/03-work-queue/src/lib.rs) | WorkQueue lives entirely inside spawn_blocking |
| Cancel pending async operations | [Cancellation, chapter 05](../../chapters/05-concurrency-async/04-async-pipeline/src/lib.rs) | Biased select at both receive and forwarding boundaries |
| Retain failure categories and sources | [Error design, chapter 04](../../chapters/04-rust-native/05-error-design/src/lib.rs) | ServerError keeps state, queue, cancellation, and JoinError cases |

[ServerBuilder](src/lib.rs) defaults to one worker and bridge capacity one.
`build` needs no runtime and starts no threads. `start` checks the transition
to Connected; starting twice fails. `serve(&mut self, Receiver<Job>, cancel)`
requires Connected and a Tokio runtime. A Job contains an arbitrary ID and a
u32 value; the response keeps the ID and squares the value into u64. Duplicate
IDs are allowed. Receive order, not ID or completion order, determines output.

The caller owns the bounded ingress sender and cancellation sender. Start the
producer and service concurrently, as in [main.rs](src/main.rs). Drop all
ingress senders for normal EOF, while retaining the cancellation sender.
Sending cancellation **or dropping its sender** requests cancellation. Ready
cancellation wins over buffered requests/EOF. It drops ingress immediately,
releases blocked producers, closes the bridge, drains/joins already accepted
queue jobs, and returns Cancelled without partial responses. Queue/worker
failures take precedence if cleanup itself fails. Cancellation does not undo
work already accepted; it may wait for that work to finish.

After EOF, error, or cancellation, the server is Disconnected and can be
started again. Dropping a polled `serve` future also closes input and resets
state, but its blocking task finishes cleanup in the background; only driving
`serve` to completion guarantees workers have joined before control returns.
Use the cancellation signal and await the result when cleanup must complete.

[Integration tests](tests/server.rs) cover zero configuration, invalid states,
restart, ordered work beyond channel capacity, maximum arithmetic, empty EOF,
pending cancellation, cancellation priority, cancellation-sender drop, blocked
producer release, and future drop. They use explicit Pending polls and
five-second timeouts, without sleeps.

This is an in-process request server, not an HTTP/TCP implementation. Tokio
is reused for the executor, async channels, selection, and the blocking bridge;
the queue and workers use the standard library. Input buffers are bounded,
but completed results accumulate until shutdown, so the workload must be
finite. Thread creation can panic; unexpected queue panics become Worker
errors at the blocking-task boundary where possible. No throughput claim is
made. Exercise: design streaming responses and specify their behavior under
cancellation before adding a socket adapter. See the
[project lesson](../../docs/course/06-projects.md#async-server).

<!-- study-notes -->

---

## Study notes (Cornell)

### Q. 왜 `spawn_blocking` 안에 WorkQueue를 두는가?
- 표준 라이브러리 큐의 `send`/`join`은 스레드를 막습니다. async executor 밖에서 실행해야 합니다.

### Q. 취소 시 순서는?
- 입력 닫기 → 생산자 풀기 → bridge 닫기 → 수락한 작업 drain/join → `Cancelled`

### Q. `serve` future를 drop하면?
- 입력은 닫히고 상태가 초기화되지만 정리는 배경에서 끝납니다. join 보장은 끝까지 await할 때만입니다.

## 요약
이 프로젝트는 종료 설계 수업입니다. "취소를 요청함"과 "정리가 끝남"은 다른 사건입니다.

## 발표·토론 (QEC)
| 질문 | 근거로 볼 곳 | 결론을 써 보기 |
|---|---|---|
| bounded 입력만으로 메모리가 제한되는가? | README의 결과 누적 설명 | |
| 취소와 EOF가 동시에 준비되면? | `tests/server.rs` | |
