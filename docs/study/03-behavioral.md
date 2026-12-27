# 03. 행동 패턴

## State: 재시도 future (High)
**문제:** 재시도는 "호출 → 정책 대기 → 서비스 준비 대기 → 재호출"입니다. `poll`은 기다려야 할 때마다 **함수에서 빠져나갑니다**.

**없다면** (added)
```rust
let mut called = false; let mut waiting = false; // 불가능한 조합이 생긴다
```

**해법:** `tower/retry/future.rs:29-41,74-106`: `Called { future } → Waiting { waiting } → Retrying`

**왜**
- 🔒 `poll`이 반환하면 지역 변수는 사라집니다. "어디까지 했는지"를 구조체에 저장해야 합니다.
- ⚖️ bool 여러 개 대신 enum이면 각 상태에 필요한 데이터만 가지며, `match` 누락을 컴파일러가 잡습니다.
- ⚖️ `async fn`으로 쓰면 컴파일러가 상태 머신을 만듭니다. 다만 `Service::Future`처럼 타입 이름이 필요한 곳에서는 직접 쓰거나 boxing합니다.

**대가:** 직접 쓴 `poll`은 읽기 어렵고 pin 처리가 필요합니다.

## Visitor: serde (High)
**문제:** 데이터 타입 N개와 포맷 M개(JSON, TOML, …)를 모두 연결해야 합니다.

**없다면:** `User::from_json`, `User::from_toml`, `Order::from_json`… N×M개.

**해법:** 포맷(`Deserializer`)이 입력을 읽고, 타입이 준 `Visitor`의 알맞은 메서드를 부릅니다(`serde_core/de/mod.rs:945,1317`). 📄 최소 길이 문자열만 받는 visitor 예제가 `de/mod.rs:1285-1307`에 있습니다.

**왜**
- ⚖️ N×M이 N+M이 됩니다.
- 🔒 입력에 무엇이 올지는 실행해 봐야 알지만, 결과 타입은 타입마다 다릅니다. "입력 종류"(포맷이 결정)와 "처리 방법"(타입이 결정)의 **이중 선택**이 필요합니다.
- ⚖️ 대안은 먼저 `Value` 트리를 만들고 변환하는 것입니다. 단순하지만 중간 할당이 생깁니다.

**대가:** 직접 구현하면 장황합니다. 그래서 대부분 `derive`를 씁니다.

**두 번째 예:** `tracing`의 `Visit`(`tracing-core/field.rs:275-352`). 📄 subscriber가 값을 문자열로 포맷하지 않고 **타입이 있는 데이터**로 받게 합니다.

**흔한 오해:** 요소 종류가 적고 고정이면 `enum` + `match`가 낫습니다. Visitor는 양쪽이 모두 늘어날 때 씁니다.

## Chain of Responsibility (High)
**문제:** 요청을 일반 경로가 못 처리하면 fallback으로 넘겨야 합니다.

**해법:** `axum/routing/mod.rs:417-425`
```rust
let (req, state) = match self.inner.path_router.call_with_state(req, state) {
    Ok(future) => return future,
    Err((req, state)) => (req, state),   // 소유권을 돌려받아 다음으로
};
```

**왜**
- 🔒 `req`를 넘기면 소유권이 이동합니다. 실패 시 `Err`로 **돌려받아야** 다음 처리자에게 줄 수 있습니다. 러스트다운 책임 연쇄의 핵심 모양입니다.
- ⚖️ 여기는 단계가 고정이라 `dyn Handler` 목록 대신 직선 코드를 씁니다. 런타임에 단계를 바꾸려면 목록이 필요합니다.

**변형:** extractor는 앞에서 실패하면 즉시 응답하고 끝냅니다(`axum-core/extract/tuple.rs:32-40`).

## Observer: broadcast와 watch (High)
**문제:** 사건 하나를 여러 task에 알려야 합니다. 구독자는 제각각의 속도로 읽습니다.

**없다면:** 콜백 목록 `Vec<Box<dyn Fn(Event)>>`. 콜백이 발행자 스레드에서 돌아 느린 하나가 모두를 막고, 해지와 수명 관리가 어렵습니다.

**해법:** 채널. `broadcast`(`tokio/sync/broadcast.rs:660,721`), `watch`(`sync/watch.rs:836`)

**왜**
- 🔒 task는 서로의 상태를 빌릴 수 없습니다(수명·`Send`). 값을 **보내는** 방식이 맞습니다.
- ⚖️ 느린 구독자 처리에는 세 가지 길이 있습니다: 발행자를 막기, 메모리를 무한히 쓰기, 버리기. broadcast는 버리고 `Lagged`로 알립니다(`broadcast.rs:1354`).
- 📄 watch는 **마지막 값만** 보관합니다. 설정 변경처럼 중간 값이 필요 없는 경우입니다.

**대가:** 콜백과 달리 처리 완료를 발행자가 알 수 없습니다.
**선택 기준:** 모든 사건이 필요하면 broadcast, 현재 상태만 필요하면 watch.

## Strategy (Medium)
- **해법:** `retry::Policy`(`tower/retry/policy.rs:46`), `axum::serve::Listener`(`axum/serve/listener.rs:9`)
- **왜:** ⚖️ "언제 재시도할지"는 앱마다 다른데 재시도 루프는 같습니다. 라이브러리는 루프를, 사용자는 규칙을 가집니다.
- **비교:** 선택지가 고정이면 enum으로 충분합니다. `MissedTickBehavior`(`tokio/time/interval.rs:176`)

## Command (Medium)
- **해법:** `Message { request, span, tx }`(`tower/buffer/message.rs:6`)를 큐에 넣고 worker가 실행(`worker.rs:153-177`)
- **왜:** 🔒 다른 task에서 실행하려면 호출을 **값**으로 만들어야 합니다. 함수 호출은 채널로 보낼 수 없습니다.
- **주의:** undo가 없는 형태입니다.

## Template Method (Medium)
- **해법:** `Visitor`는 `expecting`만 필수이고 `visit_*`에는 기본 구현이 있습니다(`serde_core/de/mod.rs:1343-1394`). `Schedule::yield_now`도 기본 구현(`tokio/runtime/task/mod.rs:321`)
- **왜:** 🔒 상속이 없으므로 trait 기본 메서드가 그 자리를 맡습니다.

## Iterator (Medium)
- **해법:** `PermitIterator`(`tokio/sync/mpsc/bounded.rs:1760`)
- **왜:** 표준 trait을 구현하면 `for`와 조합자를 그대로 씁니다. 비동기 순회(`JoinSet::join_next`)는 다음 항목을 **기다려야** 해서 표준 `Iterator`로 표현할 수 없습니다.

## Mediator · Memento · Interpreter (Medium, 약한 예)
- **Mediator:** worker 간 전달이 `Shared`를 거칩니다(`worker.rs:171,1424`). 의도한 패턴인지는 알 수 없습니다.
- **Memento:** `Policy::clone_request`(`tower/retry/policy.rs:89`)는 재실행용 사본 보관입니다. 🔒 요청을 `call`에 넘기면 소유권이 사라지므로 **미리** 복제해야 합니다. 복원 가능한 상태 스냅샷이라는 정석과는 다릅니다.
- **Interpreter:** 읽은 소스에서 못 찾았습니다. 강의에서는 작은 수식 평가기 예제를 직접 쓰는 편이 낫습니다.

👉 **수업 토론:** 억지로 끼워 맞추지 않는 것도 설계 능력입니다.

## 연습문제
1. (서술) `poll` 기반 코드에서 상태 enum이 필요한 이유는?
2. (판단) 노드 종류가 3개로 고정된 AST에 Visitor를 쓰겠습니까?
3. (코드) `Result<Response, Request>`로 소유권을 돌려주는 처리자 사슬을 작성하세요.
4. (판단) 실시간 시세 화면과 결제 감사 로그에 각각 어떤 채널을 쓰겠습니까?

## 해답
1. 반환하면 지역 변수가 사라지므로 진행 위치와 데이터를 저장해야 합니다.
2. 보통 아니요. `enum`+`match`가 짧고 누락을 잡아 줍니다. 외부 사용자가 연산을 많이 추가한다면 재검토합니다.
3. 핵심: `trait Handler { fn handle(&self, r: Request) -> Result<Response, Request>; }` 순회하며 `Err(r)`를 다음에 전달.
4. 시세는 `watch`(최신 값). 감사 로그는 유실이 안 되므로 bounded `mpsc`(broadcast는 버릴 수 있음).
