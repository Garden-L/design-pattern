# Code reading: tokio · axum · tower로 읽는 디자인 패턴
2026-12-28 · Goal: 강의 챕터 00~05의 패턴이 실제 오픈소스에서 어떻게 쓰였는지 파악

표기: **◎** 명확히 사용 · **△** 변형·유사(해석이 필요함) · **✕** 읽은 범위에서 못 찾음

경로의 첫 마디는 crate 이름이며 `src/` 아래를 가리킵니다. 예: `tokio/sync/mpsc/chan.rs:40`. 줄 번호는 아래 버전 기준입니다.

## Overview
- **Stack:** Rust. tokio 1.54.1(MSRV 1.85), axum 0.8.9, axum-core 0.5.6, tower 0.5.3, tower-layer 0.3.3, tower-service 0.3.3, serde_core 1.0.230, tracing-core 0.1.36, http 1.6.0, bytes 1.12.2, syn 2.0.119
- **소스 위치:** `~/.cargo/registry/src/index.crates.io-*/<crate>-<version>/src/`
- **tokio feature:** 기본값은 비어 있고 `full`이 `rt`, `rt-multi-thread`, `net`, `sync`, `time` 등을 켭니다(`tokio/Cargo.toml`).
- **Run · Test:** `[?]` 외부 crate는 빌드하거나 테스트하지 않았습니다. 이 노트는 소스 읽기 결과입니다.

### 관계
`axum`(라우팅·핸들러) → `tower`(`Service`/`Layer` 추상화) → `tokio`(런타임·I/O·채널)

### 먼저 볼 것: 패턴별 가장 좋은 예
| 공부할 패턴 | 여기부터 읽기 |
|---|---|
| Builder | `tokio/runtime/builder.rs` |
| Decorator | `tower-layer/lib.rs`, `stack.rs` |
| Actor · Command | `tower/buffer/` |
| Visitor | `serde_core/de/mod.rs` |
| Typestate | `axum/routing/mod.rs`의 `Router<S>` |
| RAII | `tokio/sync/mpsc/bounded.rs`의 `Permit` |
| 책임 연쇄 | `axum/routing/mod.rs:417` |
| Bridge | `tokio/sync/mpsc/chan.rs` |
| Work Queue | `tokio/runtime/scheduler/multi_thread/` |

## Entry points
- `tokio/runtime/builder.rs:278,293,1150`: `Builder::new_current_thread` / `new_multi_thread` → `build`
- `tokio/task/spawn.rs:174`: `tokio::spawn`
- `axum/routing/mod.rs:146,178`: `Router::new` → `route`
- `axum/serve/mod.rs:97`: `axum::serve`
- `tower/builder/mod.rs:106`: `ServiceBuilder`

## A flow traced: `tokio::spawn` 한 번
1. `tokio/task/spawn.rs:174,188`: `spawn`이 `spawn_inner`로 넘깁니다.
2. `tokio/task/spawn.rs:208-211`: task id를 만들고 추적용으로 감싼 뒤 `context::with_current`를 부릅니다.
3. `tokio/runtime/context/current.rs:37`: thread-local에서 현재 런타임 handle을 찾습니다. 없으면 `TryCurrentError`이고 `spawn`은 panic합니다.
4. `tokio/runtime/scheduler/mod.rs:149-157`: `Handle` enum을 `match`해 current-thread 또는 multi-thread로 보냅니다.
5. `tokio/runtime/scheduler/multi_thread/handle.rs:55,65`: `bind_new_task`를 부릅니다. 이어지는 task 생성과 큐 투입 세부는 `[?] not read`입니다.
6. `tokio/runtime/scheduler/multi_thread/worker.rs:571-622`: worker 루프가 `next_task` → 없으면 `steal_work` → 그래도 없으면 `park` 순으로 돕니다.
7. `worker.rs:648` `run_task` → `tokio/runtime/task/harness.rs:153` `poll`: future를 실제로 poll합니다.

## A flow traced: axum 요청 한 건
1. `axum/serve/mod.rs:190`: `listener.accept()`
2. `axum/serve/mod.rs:376-377`: `make_service.call(..)`로 이 연결용 service를 만듭니다.
3. `axum/serve/mod.rs:385,389`: `TowerToHyperService`로 감싸 `tokio::spawn`합니다.
4. `axum/routing/mod.rs:417-425`: path router → fallback router 순으로 처리를 시도합니다.
5. `axum/handler/mod.rs:238-255`: extractor를 순서대로 실행하고 handler를 부른 뒤 `into_response`합니다.

## Module map
의존 방향은 읽은 `use`와 호출에서 본 범위입니다.

- `tokio/runtime/`: 스케줄러, task, I/O·time driver, blocking pool
- `tokio/sync/`: 채널과 비동기 잠금. `mutex`·`rwlock`·bounded `mpsc`가 semaphore 위에 올라갑니다.
- `tokio/io/`, `net/`, `fs/`: 비동기 I/O. `net`은 I/O driver를, `fs`는 blocking pool을 씁니다.
- `tokio/macros/`: `select!`, `join!`, feature 게이트 `cfg_*!`
- `axum/routing/`, `handler/`, `extract/`, `response/`: 경로 매칭 → 핸들러 → 입력 추출 → 출력 변환
- `tower/`: timeout, retry, buffer, load 같은 `Service` 조합기

## Key types
- **`Service<Request>`** (`tower-service/lib.rs:311`): 요청을 받아 future를 돌려주는 계약. `poll_ready`(340), `call`(355)
- **`Layer<S>`** (`tower-layer/lib.rs:95`): service를 받아 감싼 service를 만듭니다.
- **`Router<S>`** (`axum/routing/mod.rs:68`): `Arc<RouterInner<S>>`. `S`는 아직 채워지지 않은 상태 타입입니다.
- **`Handler<T, S>`** (`axum/handler/mod.rs:148`): 일반 async 함수를 핸들러로 다루는 trait
- **`scheduler::Handle`** (`tokio/runtime/scheduler/mod.rs:29`): 런타임 종류를 담은 enum
- **`Chan<T, S>`** (`tokio/sync/mpsc/chan.rs:52`): mpsc의 공유 본체. `S`가 용량 정책입니다.

## 챕터별 패턴 분석

### 00. 기초: 설계 계약
- **trait로 계약 고정 ◎**: `Service`, `Layer`, `AsyncRead`가 구현과 호출자를 분리합니다.
- **sealed trait ◎**: `tokio/net/addr.rs:19`의 `ToSocketAddrs: sealed::ToSocketAddrsPriv`는 사용자가 호출은 하되 새로 구현하지는 못하게 막습니다.

### 01. 생성 패턴
| 패턴 | 판정 | 근거 | 읽을 점 |
|---|---|---|---|
| Factory Method | ◎ | `tower/make/make_service.rs:21,48`, `axum/serve/mod.rs:376` | 연결마다 `make_service`가 새 service를 만듭니다. 서버는 구체 타입을 모릅니다. |
| Abstract Factory | △ | `serde_core/ser/mod.rs:355-409` | `Serializer`의 연관 타입 `SerializeSeq`·`SerializeMap`·`SerializeStruct`가 한 포맷의 제품군을 묶습니다. 객체가 아닌 타입 수준의 팩토리입니다. |
| Builder | ◎ | `tokio/runtime/builder.rs:55,586,1150` | `&mut Self` 체이닝 후 `build`. 그 밖에 `ServiceBuilder`, `process::Command`, `fs::OpenOptions`, `http::request::Builder`. |
| Prototype | △ | `axum/handler/mod.rs:148`(`Handler: Clone`), `tokio/sync/broadcast.rs:1424`(`resubscribe`) | `Clone`으로 사본을 만듭니다. trait object 복제(`clone_box`) 예는 확인하지 않았습니다. |
| Object Pool | △ | `tokio/runtime/blocking/pool.rs:20,77-100`, `tokio/sync/mpsc/list.rs:200` | 스레드를 `thread_cap`까지 두고 `keep_alive` 동안 재사용합니다. mpsc는 다 쓴 블록을 재활용합니다. 대여·반납 API를 가진 객체 풀은 아닙니다. |
| Dependency Injection | ◎ | `tokio/runtime/driver.rs:47-55`, `axum/extract/state.rs:301-303` | driver는 `Cfg`를 받아 부품을 조립합니다. axum은 `State<T>`로 의존성을 핸들러에 넣습니다. |
| Singleton 대안 | ◎ | `tokio/runtime/context.rs:82`, `tokio/signal/registry.rs:144-149`, `tracing-core/dispatcher.rs:254,299` | 런타임은 전역 객체 대신 thread-local context를 씁니다. 시그널은 프로세스 전체 자원이라 `OnceLock` 전역입니다. tracing은 `with_default`(범위)와 `set_global_default`(전역)를 둘 다 줍니다. |

### 02. 구조 패턴
| 패턴 | 판정 | 근거 | 읽을 점 |
|---|---|---|---|
| Adapter | ◎ | `axum/serve/mod.rs:385`, `tokio/util/wake.rs:33-51` | `TowerToHyperService`는 tower service를 hyper에 맞춥니다. `waker_ref`는 `Arc<W: Wake>`를 표준 `Waker`로 바꿉니다. |
| Bridge | ◎ | `tokio/sync/mpsc/chan.rs:40,52,593,617` | 채널 동작(`Chan<T, S>`)과 용량 정책(`Semaphore` trait의 bounded·unbounded 구현)이 따로 변합니다. |
| Composite | △ | `tower-layer/stack.rs:6-30`, `axum/routing/mod.rs:209,252` | `Stack`은 두 `Layer`를 다시 `Layer`로 만듭니다. `Router`는 `nest`·`merge` 결과도 `Router`입니다. |
| Decorator | ◎ | `tower/timeout/mod.rs:19,48`, `tokio/io/util/buf_writer.rs:32,119` | 안쪽 것과 같은 trait을 구현하면서 시간 제한·버퍼를 더합니다. |
| Facade | ◎ | `axum/serve/mod.rs:97`, `tokio/net/tcp/stream.rs` | accept 루프, spawn, graceful shutdown이 `serve` 한 번에 숨습니다. |
| Flyweight | △ | `http/header/name.rs:44-82`, `bytes/bytes.rs:101-113,1070,1363` | 표준 헤더는 문자열 대신 enum 값입니다. `Bytes`는 버퍼를 복사하지 않고 공유합니다. |
| Proxy | ◎ | `tower/buffer/service.rs:19,120-122` | `Buffer`는 `Service`처럼 보이지만 요청을 다른 task의 진짜 service로 보냅니다. |
| Newtype | ◎ | `tokio/time/error.rs:47`, `axum/json.rs:97`, `axum/extract/state.rs:301` | `Elapsed(())`는 생성을 막고, `Json<T>`는 같은 `T`에 추출·응답 동작을 붙입니다. |

Decorator의 핵심(`tower-layer/stack.rs:25-28`, 주석·공백 생략):
```rust
fn layer(&self, service: S) -> Self::Service {
    let inner = self.inner.layer(service);
    self.outer.layer(inner)
}
```

### 03. 행동 패턴
| 패턴 | 판정 | 근거 | 읽을 점 |
|---|---|---|---|
| Strategy | ◎ | `tower/retry/policy.rs:46`, `axum/serve/listener.rs:9`, `tower/load/mod.rs:80` | 재시도 규칙, 연결 수락 방식, 부하 측정을 trait 구현으로 바꿉니다. enum 버전은 `tokio/time/interval.rs:176`. |
| Observer | ◎ | `tokio/sync/broadcast.rs:660,721`, `tokio/sync/watch.rs:836`, `tokio/signal/registry.rs:65-84` | broadcast는 모든 메시지, watch는 최신 값 변화를 알립니다. 느린 구독자는 `Lagged`를 받습니다(`broadcast.rs:1354`). |
| Command | ◎ | `tower/buffer/message.rs:6`, `worker.rs:153-177` | 요청과 응답 통로를 값(`Message`)으로 만들어 큐에 넣고 나중에 실행합니다. undo는 없습니다. |
| State | ◎ | `tower/retry/future.rs:29-41,74-106` | `Called → Waiting → Retrying` 전이를 enum과 `match`로 표현합니다. |
| Chain of Responsibility | ◎ | `axum/routing/mod.rs:417-425`, `axum-core/extract/tuple.rs:32-40` | 앞 router가 못 처리하면 요청을 돌려받아 다음으로 넘깁니다. extractor는 실패하면 거기서 끊습니다. |
| Iterator | ◎ | `tokio/sync/mpsc/bounded.rs:1760`, `tokio/runtime/scheduler/multi_thread/queue.rs:324` | 표준 `Iterator` 구현. `JoinSet::join_next`(`task/join_set.rs:296`)는 비동기 순회에 가깝습니다. |
| Visitor | ◎ | `serde_core/de/mod.rs:1317-1693`, `tracing-core/field.rs:275-352`, `syn/gen/visit.rs:28,134` | 가장 공부하기 좋은 것은 serde입니다. 입력 포맷이 타입을 판별해 알맞은 `visit_*`를 부릅니다. tokio에서는 찾지 못했습니다. |
| Template Method | ◎ | `serde_core/de/mod.rs:1343-1394`, `tokio/runtime/task/mod.rs:306-328` | 필수 메서드(`expecting`, `schedule`)만 구현하고 나머지는 기본 메서드를 씁니다. |
| Mediator | △ | `tokio/runtime/scheduler/multi_thread/worker.rs:171,1354,1424` | worker끼리의 작업 전달과 깨우기가 공유 구조(`Shared`)를 거칩니다. 중재자로 의도해 설계했는지는 알 수 없습니다. |
| Memento | △ | `tower/retry/policy.rs:89`(`clone_request`) | 재실행을 위해 요청 사본을 보관합니다. 객체 상태를 저장·복원하는 정석 Memento는 못 찾았습니다. tokio의 `Snapshot`(`runtime/task/state.rs:12`)은 원자적 상태값 읽기일 뿐입니다. |
| Interpreter | ✕ | 해당 없음 | 읽은 crate에서 AST를 평가하는 구조를 확인하지 못했습니다. `syn`은 파서와 visitor이지 evaluator가 아닙니다. |

### 04. 러스트 고유 설계
| 설계 | 판정 | 근거 | 읽을 점 |
|---|---|---|---|
| Enum 상태 머신 | ◎ | `tokio/io/util/copy_bidirectional.rs:10-40`, `tokio/runtime/task/core.rs:225` | `Running → ShuttingDown → Done` |
| Typestate | ◎ | `tokio/sync/mpsc/bounded.rs:1847`, `axum/routing/mod.rs:408,569` | 아래 설명 참고 |
| RAII | ◎ | `bounded.rs:1733`, `tokio/sync/mutex.rs:964`, `tokio/runtime/context/current.rs:75`, `tokio/task/join_set.rs:591` | drop이 permit 반납, 잠금 해제, context 복원, task 정리를 맡습니다. |
| 내부 가변성 | ◎ | `tokio/runtime/context.rs:36-65`, `current.rs:50`, `tokio/sync/task/atomic_waker.rs:27` | 스레드 안에서는 `Cell`/`RefCell`, 스레드 사이에서는 atomic을 씁니다. |
| 에러 설계 | ◎ | `tokio/sync/mpsc/error.rs:8`, `tokio/runtime/task/error.rs:9-15,171` | `SendError<T>`는 못 보낸 값을 돌려줍니다. `JoinError`는 취소와 panic을 구분합니다. |
| 확장 trait | ◎ | `tokio/io/util/async_read_ext.rs:65,1456` | `impl<R: AsyncRead + ?Sized> AsyncReadExt for R {}` |
| 함수 합성 | ◎ | `axum/handler/mod.rs:227-262`, `tower/builder/mod.rs:132` | 평범한 async 함수가 `Handler`가 되고, layer는 타입으로 쌓입니다. |
| 매크로 | ◎ | `tokio/macros/cfg.rs:498`, `tokio/macros/select.rs:559`, `axum/handler/mod.rs:262` | `cfg_rt!`는 feature 게이트, `all_the_tuples!`는 인자 개수별 구현 생성 |

Typestate 두 가지:
- `OwnedPermit::send(mut self, value) -> Sender<T>`: permit을 소비하므로 한 번 예약으로 두 번 보낼 수 없습니다.
- `Router<S>`: `with_state`가 타입을 바꾸고, `Service`는 `Router<()>`에만 구현됩니다. 상태를 안 넣은 router를 서버에 넘기면 컴파일이 실패합니다.

### 05. 동시성·비동기
| 패턴 | 판정 | 근거 | 읽을 점 |
|---|---|---|---|
| Actor | ◎ | `tower/buffer/worker.rs:23-28,147-185` | worker task 하나가 service를 소유하고 mpsc로 받아 oneshot으로 답합니다. |
| Work Queue | ◎ | `tokio/runtime/scheduler/multi_thread/queue.rs:29-36,417`, `inject.rs:24,56,62`, `worker.rs:1091-1100,1168` | worker별 local queue, 공용 inject queue, work stealing. 일정 tick마다 공용 큐를 먼저 봐서 굶주림을 막습니다. |
| Channel Pipeline | △ | `tokio/io/util/copy_bidirectional.rs:137-138` | 방향별 전송 상태를 함께 진행합니다. 단계를 채널로 잇는 범용 파이프라인은 찾지 못했습니다. |
| Async Pipeline | ◎ | `tower/builder/mod.rs:106-263`, `axum/handler/mod.rs:238-255` | timeout·retry·buffer를 쌓고, 요청이 추출 → 처리 → 응답 변환을 거칩니다. |
| Backpressure | ◎ | `tokio/sync/mpsc/bounded.rs:816-821`, `tower-service/lib.rs:340` | `send`는 `reserve`를 기다리고, `Service`는 `poll_ready`로 받을 수 있는지 먼저 알립니다. |
| Graceful shutdown | ◎ | `axum/serve/mod.rs:275-282,397-409` | watch 채널로 신호를 보내고 `select!`로 받아 `graceful_shutdown` 합니다. |

## Conventions
- feature 게이트는 `cfg_rt!` 같은 매크로로 묶습니다(`tokio/macros/cfg.rs:498`).
- 동기화 타입은 `loom` 모듈을 거쳐 가져옵니다(`tokio/loom/mod.rs:7-14`). 동시성 검사 때 mock으로 바꾸기 위한 구조입니다.
- 공개 API 뒤의 확장 지점은 `pub(crate) trait`입니다(`Schedule`, `Semaphore`, `Wake`).
- tower의 조합기는 `Layer` 타입과 `Service` 타입이 짝을 이룹니다.

## Surprises
- `tokio/runtime/task/raw.rs:24-75`는 trait object 대신 직접 만든 `Vtable`로 task 타입을 지웁니다. `bytes`도 같은 방식입니다(`bytes/bytes.rs:113`).
- `tokio::sync::Mutex`는 permit 1개짜리 semaphore입니다(`tokio/sync/mutex.rs:136,363-367`).
- 학습 예제와 달리 실제 코드는 여러 패턴이 겹칩니다. `tower::Buffer`는 Proxy, Command, Actor를 동시에 보여 줍니다.
- 강의 workspace는 `unsafe_code = "forbid"`지만 tokio 내부는 `unsafe`를 씁니다. 스케줄러·task 코드는 패턴의 모양만 참고하세요.

## 추천 읽기 순서
1. `tower-service` → `tower-layer`: 짧고 Decorator가 분명합니다.
2. `tower/buffer/`: Proxy·Command·Actor
3. `axum/handler/mod.rs`, `routing/mod.rs`: 책임 연쇄·Typestate·함수 합성
4. `serde_core/de/mod.rs`: Visitor·Template Method
5. `tokio/sync/mpsc/`: Bridge·RAII·Backpressure
6. `tokio/runtime/`: Work Queue·State (가장 어렵습니다)

## Questions for the team
오픈소스라 물어볼 팀이 없으므로, 더 확인할 항목으로 남깁니다.
- [ ] `bind_new_task` 이후 task가 큐에 들어가는 정확한 경로
- [ ] `matchit`(axum의 경로 매칭, `axum/routing/path_router.rs:479`) 내부 구조. 읽지 않았습니다.
- [ ] Interpreter 예를 채울 crate 후보(표현식·필터 평가기) 조사
- [ ] 정석 Memento 예가 있는 crate 조사
