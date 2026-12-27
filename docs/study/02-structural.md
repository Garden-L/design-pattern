# 02. 구조 패턴

## Decorator: tower의 Service와 Layer (High)
**문제:** 모든 서버에 timeout, 재시도, 로깅, 동시 요청 제한이 필요합니다. 조합과 순서는 앱마다 다릅니다.

**없다면** (added)
```rust
async fn handle(req: Request) -> Response {
    log(&req);
    let r = timeout(SECS, retry(3, || business(req.clone()))).await;
    // 핸들러마다 복사. 순서를 바꾸려면 전부 고친다.
}
```

**해법:** 계약 하나(`tower-service/lib.rs:311`)와 감싸기 하나(`tower-layer/lib.rs:95`)
```rust
pub trait Service<Request> {
    type Response; type Error;
    type Future: Future<Output = Result<Self::Response, Self::Error>>;
    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>>;
    fn call(&mut self, req: Request) -> Self::Future;
}
```
`Timeout<S>`도 `Service`이고(`tower/timeout/mod.rs:19,48`) 안에 `S: Service`를 가집니다. `Stack`은 두 Layer를 합칩니다(`tower-layer/stack.rs:25-28`).

**왜**
- 🔒 상속이 없으므로 "부모 클래스에 기능 추가"는 불가능합니다. 같은 trait을 구현하는 wrapper가 방법입니다.
- ⚖️ 조합이 2ⁿ개입니다. `TimeoutRetryLogService`처럼 타입을 만들면 폭발합니다.
- ⚖️ 제네릭이라 `dyn` 없이 정적 디스패치가 됩니다.
- 📄 `poll_ready`가 따로 있는 이유: 용량이 찼으면 `Pending`을 돌려 **요청을 만들기 전에** 밀어낼 수 있습니다.

**대가:** 타입 이름이 `Timeout<Retry<P, Buffer<..>>>`처럼 중첩되고 컴파일 에러가 길어집니다. 순서가 의미를 바꿉니다(timeout이 retry 바깥이면 전체 시간 제한, 안이면 시도당 제한).

**쓰지 말 것:** 한 곳에서 한 번만 쓰는 로직이라면 함수 호출이 낫습니다.

## Adapter (High)
**문제:** axum과 tower는 tower의 `Service`를 쓰지만 hyper는 자체 `Service` trait을 요구합니다.

**해법:** `TowerToHyperService::new(tower_service)`(`axum/serve/mod.rs:385`)

**왜**
- 🔒 두 trait 모두 내 것이 아닐 때는 정의를 고칠 수 없습니다. 중간 타입이 필요합니다.
- ⚖️ (added) 두 계약은 모양이 다릅니다. hyper의 `call`은 `&self`이고 `poll_ready`가 없습니다.
- 같은 원리: `waker_ref`는 `Arc<W: Wake>`를 표준 `Waker`(vtable 기반)로 바꿉니다(`tokio/util/wake.rs:33-51`).

**대가:** 층이 하나 늘고, 두 계약의 차이(배압 등)를 어댑터가 떠안습니다.

## Bridge: 채널과 용량 정책 (High)
**문제:** bounded와 unbounded 채널은 송수신 로직이 거의 같고 "자리가 있는가"만 다릅니다.

**없다면:** 채널 코드를 두 벌 유지하고 버그를 두 번 고칩니다.

**해법:** `Chan<T, S>` 본체 하나 + `trait Semaphore` 구현 두 개 (`tokio/sync/mpsc/chan.rs:40,52,593,617`)

**왜**
- ⚖️ 두 축(데이터 전달 / 용량 관리)이 따로 변합니다. 조합으로 분리하면 한 벌만 유지합니다.
- ⚖️ 제네릭 `S`라 unbounded에는 bounded의 대기 비용이 섞이지 않습니다.
- `pub(crate)`이므로 사용자는 이 구조를 몰라도 됩니다.

**대가:** 코드를 읽을 때 두 곳을 오가야 합니다. 구현이 하나뿐이라면 과설계입니다.

## Proxy (Medium)
- **해법:** `Buffer`는 `Service`처럼 보이지만 요청을 다른 task의 진짜 service로 보냅니다(`tower/buffer/service.rs:120-122`).
- **왜:** 📄 하나의 service에 handle을 여러 개 주고 싶을 때, 즉 `Clone`하게 만들고 싶을 때 씁니다. 자세한 이유는 05 Actor.
- **Decorator와 구분:** Decorator는 **기능을 더하고**, Proxy는 **접근 방식을 바꿉니다**.

## Newtype (Medium)
- **해법:** `Json<T>`(`axum/json.rs:97`), `Elapsed(())`(`tokio/time/error.rs:47`)
- **왜:** 🔒 `T`에 `FromRequest`를 직접 구현하면 모든 타입이 "JSON 본문"으로 고정됩니다. 감싸는 타입이 "어떻게 읽을지"를 고릅니다. 외부 타입에 외부 trait을 구현할 수 없는 orphan rule도 newtype으로 피합니다. ⚖️ `Elapsed`의 비공개 필드는 외부 생성을 막습니다.

## Facade (Medium)
- **해법:** `axum::serve(listener, app)`(`axum/serve/mod.rs:97`)
- **왜:** ⚖️ accept 루프, 연결별 spawn, HTTP 처리, 종료 신호를 매번 쓰게 하지 않습니다.
- **대가:** 세밀한 제어가 필요하면 아래 계층(hyper)으로 내려가야 합니다.

## Composite (Medium, 변형)
- **해법:** `Stack<Inner, Outer>`는 Layer 둘을 다시 Layer로 만듭니다. `Router::merge`/`nest`의 결과도 `Router`입니다(`axum/routing/mod.rs:209,252`).
- **왜:** 부분과 전체가 같은 타입이면 조합을 몇 번이든 반복할 수 있습니다.

## Flyweight (Medium, 변형)
- **해법:** 표준 HTTP 헤더는 enum 값(`http/header/name.rs:44`), `Bytes`는 버퍼 공유(`bytes/bytes.rs:101`)
- **왜:** ⚖️ 요청마다 같은 문자열을 할당하고 비교하는 비용을 없앱니다.

## 연습문제
1. (코드) 호출 횟수를 세는 `Count<S>`와 `CountLayer`를 작성하세요.
2. (판단) `timeout(retry(svc))`와 `retry(timeout(svc))`의 차이는?
3. (서술) Decorator, Proxy, Adapter를 "trait이 같은가", "목적"으로 구분하세요.
4. (서술) `Chan<T, S>`를 `dyn Semaphore`로 바꾸면 무엇을 잃습니까?

## 해답
1. `Count<S>`가 `Service<R>`을 구현하고 `poll_ready`는 위임, `call`에서 증가 후 위임. `Layer::layer`는 `Count { inner }` 반환.
2. 앞은 재시도 전체에 제한, 뒤는 시도마다 제한.
3. Decorator: 같은 trait, 기능 추가. Proxy: 같은 trait, 접근 제어·원격화. Adapter: 다른 trait으로 변환.
4. 정적 디스패치와 인라인 기회. 대신 타입 파라미터는 줄어듭니다.
