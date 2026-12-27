# 05. 동시성·비동기

## Actor: tower::Buffer (High)
**문제:** `Service::call`은 `&mut self`입니다. 여러 task가 같은 service(연결 하나)를 써야 합니다.

**없다면:** `Arc<tokio::sync::Mutex<S>>`. `poll_ready`로 잡은 용량은 `call`까지 이어지므로 그동안 lock을 쥐고 `.await`해야 하고, 모두가 줄을 섭니다.

**해법:** worker task 하나가 service를 **소유**하고, 나머지는 메시지를 보냅니다(`tower/buffer/worker.rs:147-185`, `service.rs:120-122`).

**왜**
- 📄 "service를 `Clone`할 수 있게 하려면 채널 뒤에 둔다. 요청마다 응답 채널을 함께 넣는다."
- 🔒 소유자가 하나면 `&mut` 접근이 lock 없이 성립합니다.
- ⚖️ Mutex도 답이 될 수 있습니다. 📄 tokio는 단순 데이터에는 `std` Mutex를 권하고, I/O 자원 공유에는 **task에 맡기고 메시지를 보내는 편이 흔히 낫다**고 설명합니다(`tokio/sync/mutex.rs` 문서).

**대가:** task·채널·oneshot 비용, 에러가 한 단계 감싸짐, worker가 죽으면 모두 실패, 처리량은 service 하나가 상한.

## Work Stealing 스케줄러 (High)
**문제:** task 수십만 개를 코어 몇 개에 고르게 나눠야 합니다.

**없다면:** 공용 큐 하나 + `Mutex`. 코어가 늘수록 잠금 경쟁이 심해집니다. 반대로 worker별 큐만 두면 한쪽은 놀고 한쪽은 밀립니다.

**해법:** local queue + 공용 inject queue + 훔치기
- 루프: `next_task` → `steal_work` → `park` (`tokio/runtime/scheduler/multi_thread/worker.rs:571-622`)
- 큐: `queue.rs:29-36,417`, `inject.rs:24`
- 일정 tick마다 공용 큐를 **먼저** 봄 (`worker.rs:1091-1100`)

**왜**
- ⚖️ 평소에는 자기 큐만 써서 경쟁이 거의 없고, 빌 때만 비용을 냅니다.
- 🔒 local만 우선하면 local이 계속 찰 때 공용 큐의 task가 영원히 기다립니다. 주기적 확인은 **공정성**에 필요합니다.
- 📄 worker가 blocking에 들어가면 그 core를 다른 스레드에 넘겨 진행을 유지합니다.
- 📄 종료 때 큐와 task 목록 **둘 다** 닫음 표시가 필요한 이유가 `worker.rs` 앞부분 주석에 있습니다. 하나만 닫으면 누수 경로가 생깁니다. 좋은 수업 자료입니다.

**대가:** 구현이 매우 어렵고 `unsafe`와 atomic이 많습니다. **직접 만들지 말고 원리를 배우세요.**

## Backpressure (High)
**문제:** 생산이 소비보다 빠르면 메모리가 끝없이 늘어납니다.

**해법:** bounded `send`는 `reserve`를 기다립니다(`tokio/sync/mpsc/bounded.rs:816-821`). `Service::poll_ready`는 받을 수 있는지 먼저 알립니다(`tower-service/lib.rs:340`).

**왜**
- 🔒 메모리는 유한하므로 과부하에서는 **기다리게 하거나, 버리거나, 거절하는** 것 중 하나를 골라야 합니다. unbounded는 선택을 미룰 뿐입니다.
- ⚖️ 어느 것을 고를지는 도메인 결정입니다. mpsc는 대기, broadcast는 버리기.
- 📄 `reserve`는 요청 순서대로 처리되며, 취소하면 줄의 자리를 잃습니다.

**대가:** 대기가 사슬을 따라 전파됩니다. 채널이 순환하면 교착할 수 있습니다.

## Pipeline (Medium)
- **해법:** 추출 → 핸들러 → 응답 변환(`axum/handler/mod.rs:238-255`), layer 적층(`tower/builder/mod.rs`)
- **왜:** ⚖️ 단계를 분리하면 각각 테스트하고 교체할 수 있습니다.
- **주의:** 채널로 단계를 잇는 범용 파이프라인은 읽은 소스에서 못 찾았습니다. 강의 workspace의 `chapters/05-concurrency-async` 예제를 함께 쓰세요.

## Graceful shutdown (Medium)
- **해법:** 종료 신호를 `watch`로 전달하고 연결 task가 `select!`로 받습니다(`axum/serve/mod.rs:275-282,397-409`).
- **왜:** 🔒 task를 그냥 drop하면 처리 중인 요청이 끊깁니다. ⚖️ 신호를 주고 **끝나기를 기다리는** 단계가 필요합니다. 📄 `watch`는 마지막 값을 보관하는 채널이라 늦게 확인해도 상태를 알 수 있습니다.

## 연습문제
1. (판단) HTTP 요청 카운터를 공유하려 합니다. Actor, `Mutex`, atomic 중 무엇을 고르겠습니까?
2. (서술) work stealing에서 공용 큐를 주기적으로 먼저 보는 이유는?
3. (코드) `mpsc` + `oneshot`으로 키-값 저장 actor를 작성하세요.
4. (서술) unbounded 채널이 문제를 해결하지 못하는 이유는?

## 해답
1. atomic. 값 하나의 증가에는 task나 lock이 과합니다.
2. local이 계속 차면 공용 큐가 굶기 때문입니다.
3. 핵심: `enum Cmd { Get { key, reply: oneshot::Sender<_> }, Set { key, value } }`, task가 `HashMap`을 소유.
4. 과부하가 메모리 증가로 바뀔 뿐 생산 속도는 조절되지 않습니다.
