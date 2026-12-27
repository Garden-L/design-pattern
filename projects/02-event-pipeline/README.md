# 02 — Event pipeline

Route `add <signed-i32>` requests, execute checked commands, notify observers,
and count accepted events through a channel actor. Prerequisites:
[chapter 03](../../chapters/03-behavioral/README.md) and
[chapter 05](../../chapters/05-concurrency-async/README.md).

From the workspace root:

```sh
cargo +stable run --quiet -p event-pipeline
cargo +stable test -p event-pipeline
```

The demo prints:

```text
balance=5
balance=3
processed=2, balance=3
```

| Requirement | Pattern / original chapter API | Project boundary |
| --- | --- | --- |
| Validate and route input | [Chain, chapter 03](../../chapters/03-behavioral/05-chain-of-responsibility/src/lib.rs) | RejectEmpty passes nonblank requests to RouteAdd |
| Change balance safely | [Command, chapter 03](../../chapters/03-behavioral/03-command/src/lib.rs) | Add executes checked arithmetic on Context |
| Deliver change notifications | [Observer, chapter 03](../../chapters/03-behavioral/02-observer/src/lib.rs) | EventBus delivers balance events in subscription order |
| Own processed count on one thread | [Actor, chapter 05](../../chapters/05-concurrency-async/02-actor/src/lib.rs) | CounterActor acknowledges each accepted command |

[EventPipeline](src/lib.rs) keeps its balance, chain, and observer bus on the
calling thread. Only metrics cross the actor mailbox. EventBus uses Rc and
RefCell and is deliberately not made Send. `metrics()` returns a read-only
view, preventing callers from changing the count.

Blank/malformed additions return `PipelineError::Chain(Rejected)`, unknown
commands return `Chain(Unhandled)`, and balance overflow returns
`Command(Overflow)`. These failures neither notify nor change balance/count.
Signed and zero amounts are valid; each accepted command increments the count
once. Observer callbacks run synchronously after acceptance; a callback panic
propagates after the balance/count update, with no transactional rollback.

`shutdown(self)` joins the actor and returns balance/count. Empty input gives
zero/zero. Drop also joins through the actor's existing RAII implementation.
Retained metrics views report `ActorError::Closed` after either path.
[Tests](tests/pipeline.rs) cover delivery order, rejected/overflowing commands,
100 acknowledged requests, empty shutdown, Drop, and retained handles, with
five-second deadlines and no sleeps.

The coordinator blocks waiting for actor replies and should not run on an
async executor. This illustrates an actor for metrics rather than making
single-threaded observers thread safe. A local counter is simpler if no
thread-owned state is required. Exercise: add a second request handler and
verify it does not run after rejection. See the
[project lesson](../../docs/course/06-projects.md#event-pipeline).

<!-- study-notes -->

---

## Study notes (Cornell)

### Q. 요청은 어떤 길을 가는가?
- 책임 연쇄(검증·라우팅) → Command(잔액) → Observer(알림) → Actor(처리 수)

### Q. 왜 EventBus는 `Send`가 아닌가?
- `Rc`/`RefCell`을 쓰고 호출 스레드에 머뭅니다. 채널을 건너는 것은 metrics뿐입니다.

### Q. 실패하면 무엇이 남는가?
- 거절·overflow는 잔액도 개수도 바꾸지 않고 알림도 없습니다. 콜백 panic은 **갱신 뒤** 전파되며 rollback이 없습니다.

## 요약
여러 패턴을 조합할 때 중요한 것은 실행 순서와 실패 시 상태입니다. 스레드 경계는 필요한 곳 하나에만 둡니다.

## 발표·토론 (QEC)
| 질문 | 근거로 볼 곳 | 결론을 써 보기 |
|---|---|---|
| metrics에 actor가 꼭 필요한가? | 위 README의 마지막 단락 | |
| 거절된 요청이 다음 처리기를 건너뛰는지 어떻게 확인하는가? | `tests/pipeline.rs` | |
