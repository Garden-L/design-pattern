# 04. 러스트 고유 설계

## RAII: Permit과 guard (High)
**문제:** 채널 자리를 잡은 뒤 보내기 전에 작업이 취소되면 자리는 누가 반납합니까?

**없다면** (added)
```rust
sem.acquire_manual().await;
let item = build().await;   // 여기서 future가 drop되면 release는 영원히 안 불린다
sem.release_manual();
```

**해법:** `Permit`의 `Drop`(`tokio/sync/mpsc/bounded.rs:1733`), `MutexGuard`(`sync/mutex.rs:964`), `JoinSet`(`task/join_set.rs:591`)

**왜**
- 🔒 future는 **어느 `.await`에서든 drop될 수 있습니다**. 그 뒤의 코드는 실행되지 않고, 실행이 보장에 가장 가까운 자리는 `Drop`입니다. `try/finally`가 없는 러스트에서 사실상 유일한 방법입니다.
- 📄 "보내지 않고 `Permit`을 drop하면 용량이 채널에 반환됩니다."

**대가:** `Drop`은 `async`가 될 수 없습니다. 비동기 정리(flush 등)는 명시적 메서드가 필요합니다. `mem::forget`하면 실행되지 않으므로 메모리 안전성을 여기에 의존해서는 안 됩니다.

**심화:** `send`를 `reserve` + `Permit::send`로 나누면, 대기 중 취소돼도 **값을 잃지 않습니다**(`bounded.rs:816-821` 참고).

## Typestate (High)
**문제:** 잘못된 순서의 호출을 실행 전에 막고 싶습니다.

**예 1:** `OwnedPermit::send(mut self, v) -> Sender<T>` (`bounded.rs:1847`). `self`를 소비하므로 예약 하나로 두 번 보낼 수 없고, 보낸 뒤 `Sender`를 돌려받습니다.

**예 2:** `Router<S>`의 `S`는 "아직 필요한 상태"입니다. `with_state`가 타입을 바꾸고(`axum/routing/mod.rs:408`), `Service`는 `Router<()>`에만 구현됩니다(`mod.rs:569`).

**왜**
- ⚖️ 런타임 검사(`Option<State>` + `unwrap`)도 가능하지만 오류가 배포 후에 나타납니다.
- 🔒 "이 메서드는 이 상태에서만 존재"를 컴파일러에게 알리려면 상태가 **타입**이어야 합니다.

**대가:** 타입 파라미터가 늘어 시그니처와 오류 메시지가 복잡해집니다. 상태가 실행 중에 정해지면 enum을 써야 합니다.

## 매크로: 가변 인자 흉내 (High)
**문제:** `async fn h()`, `fn h(a)`, `fn h(a, b)`… 모두 핸들러가 되어야 합니다.

**해법:** `all_the_tuples!(impl_handler)` (`axum/handler/mod.rs:227-262`)

**왜**
- 🔒 러스트에는 가변 인자 제네릭이 없습니다. 인자 개수마다 `impl`이 하나씩 필요하고, 손으로 쓰지 않으려면 매크로뿐입니다.
- 📄 요청 본문은 한 번만 읽을 수 있어 본문을 쓰는 extractor는 **마지막 인자**여야 합니다. 그래서 `impl`이 `$last: FromRequest`를 따로 둡니다.

**대가:** 인자 개수에 상한이 있고, 오류 메시지가 원인을 잘 가리키지 못합니다.
**함께 보기:** `cfg_rt!`(`tokio/macros/cfg.rs:498`)는 반복되는 feature 게이트를 묶습니다.

## Enum 상태 머신 (Medium)
- **해법:** `TransferState { Running, ShuttingDown, Done }` (`tokio/io/util/copy_bidirectional.rs:10-40`)
- **왜:** 03 State와 같습니다. 닫힌 상태 집합이면 `dyn State`보다 enum이 간단합니다.
- **관련:** 🔒 `spawn<F>`는 제네릭 메서드라 스케줄러를 `dyn Trait`으로 만들기 어렵습니다. 그래서 `Handle` enum + `match`를 씁니다(`tokio/runtime/scheduler/mod.rs:29,149`). ⚖️ 구현이 둘뿐이라 비용도 작습니다.

## 확장 trait (Medium)
- **해법:** `impl<R: AsyncRead + ?Sized> AsyncReadExt for R {}` (`tokio/io/util/async_read_ext.rs:1456`)
- **왜:** ⚖️ 구현자는 `poll_read` 하나만 쓰고, 편의 메서드 수십 개는 자동으로 얻습니다. 핵심 계약은 작게 유지됩니다.
- **대가:** `use`를 빠뜨리면 메서드가 안 보입니다.

## 내부 가변성 (Medium)
- **해법:** thread-local의 `Cell`/`RefCell`(`tokio/runtime/context.rs:36-65`), `AtomicWaker`(`sync/task/atomic_waker.rs:27`)
- **왜:** 🔒 `thread_local!`과 공유 객체는 `&T`만 줍니다. 바꾸려면 내부 가변성이 필요합니다. 스레드 안은 `Cell`, 사이는 atomic·lock.
- **대가:** `RefCell`은 빌림 위반이 컴파일 대신 panic이 됩니다.

## 에러 설계 (Medium)
- **해법:** `SendError<T>(pub T)`(`tokio/sync/mpsc/error.rs:8`), `JoinError`(`runtime/task/error.rs:9`), `Elapsed`(`time/error.rs:47`)
- **왜:** 🔒 `send(value)`는 소유권을 가져갑니다. 실패 때 돌려주지 않으면 호출자는 값을 잃습니다. ⚖️ `JoinError`는 취소와 panic의 대응이 달라 구분합니다.

## 함수 합성 (Medium)
- **해법:** 평범한 async 함수가 `Handler`가 됩니다(`axum/handler/mod.rs:227`). `ServiceBuilder::layer`는 `Stack` 타입을 쌓습니다(`tower/builder/mod.rs:132`).
- **왜:** ⚖️ 사용자는 trait을 몰라도 함수만 쓰면 되고, 합성 결과는 컴파일 타임에 결정됩니다.

## 연습문제
1. (서술) async 코드에서 수동 `release()`가 위험한 이유는?
2. (코드) `Connection<Closed>` / `Connection<Open>`을 만들어 닫힌 연결의 `send`를 컴파일 오류로 만드세요.
3. (서술) axum에서 `Json` extractor가 마지막이어야 하는 이유는?
4. (판단) 사용자 입력에 따라 상태가 바뀌는 편집기 모드에 typestate를 쓰겠습니까?

## 해답
1. `.await`에서 future가 drop되면 뒤 코드가 실행되지 않아 자원이 샙니다.
2. 핵심: `PhantomData<S>`, `open(self) -> Connection<Open>`, `send`는 `impl Connection<Open>`에만.
3. 본문은 한 번만 소비할 수 있습니다.
4. 아니요. 상태가 실행 중에 정해지므로 enum이 맞습니다.
