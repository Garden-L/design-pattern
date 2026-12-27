# 01. 생성 패턴

## Builder (High)
**문제:** tokio 런타임에는 worker 수, 스레드 이름, I/O·타이머 사용 여부, 훅 등 설정이 많고 대부분은 기본값이면 됩니다.

**없다면** (added)
```rust
Runtime::new(true, 4, None, true, false, None, None) // 무엇이 무엇인지 알 수 없다
```

**해법:** `tokio/runtime/builder.rs:55,278,293,1150`
```rust
let rt = tokio::runtime::Builder::new_multi_thread()
    .worker_threads(4)
    .enable_all()
    .build()?;
```

**왜**
- 🔒 러스트에는 기본 인자와 메서드 오버로딩이 없습니다. 선택 옵션이 많으면 생성자 하나로 표현할 수 없습니다.
- ⚖️ `struct Config { .. }` + `..Default::default()`도 가능합니다. 하지만 필드를 공개해야 하고, 값 검사를 넣을 자리가 없습니다. Builder는 `worker_threads(0)`이면 바로 panic합니다(`builder.rs:587`).
- ⚖️ 생성이 실패할 수 있습니다(OS 자원 확보). `build()`가 `io::Result<Runtime>`을 돌려 "설정"과 "자원 확보"를 분리합니다.

**대가:** 코드가 길어지고, 필수값 누락은 컴파일이 아니라 실행 중에 드러납니다.
**쓰지 말 것:** 필드 2~3개에 모두 필수라면 `new(a, b)`가 낫습니다.

**할 수 있어야 할 것:** Builder, `Default` 구조체, 긴 생성자를 비교해 고르기

## Singleton 대안: 전역 대신 context (High)
**문제:** `tokio::spawn(fut)`은 런타임을 인자로 받지 않습니다. 그런데 어느 런타임에 넣어야 할까요?

**없다면:** `static RUNTIME: Runtime` 전역 하나. 테스트마다 다른 런타임을 만들 수 없고, 한 프로세스에 런타임 두 개를 둘 수 없습니다.

**해법:** 스레드마다 "현재 런타임"을 저장합니다. `tokio/runtime/context.rs:82`, `context/current.rs:37,49,75`

**왜**
- 🔒 런타임은 여러 개일 수 있으므로 프로세스 전역 하나로는 표현이 안 됩니다.
- ⚖️ 대안은 handle을 모든 함수에 인자로 넘기는 것입니다. 명시적이지만 호출 사슬 전체가 오염됩니다.
- 중첩 진입은 guard가 이전 값을 저장했다가 복원합니다. 순서를 어겨 drop하면 panic합니다(`current.rs:81-85`).

**대조 사례:** OS 시그널은 프로세스에 하나뿐인 자원이라 tokio도 전역 `OnceLock`을 씁니다(`tokio/signal/registry.rs:144-149`).
👉 핵심 질문은 "하나만 만들고 싶은가"가 아니라 **"원래 하나뿐인가"**입니다.

**대가:** 의존성이 시그니처에 안 보입니다. 런타임 밖에서 `spawn`하면 컴파일은 되고 실행 중 panic합니다.

## Factory Method (Medium)
- **문제:** 서버는 연결이 올 때마다 새 service가 필요하지만 그 구체 타입을 알 필요는 없습니다.
- **해법:** `tower/make/make_service.rs:21`, `axum/serve/mod.rs:376`
- **왜:** ⚖️ `Service::call`은 `&mut self`라 연결마다 자기 인스턴스를 갖는 편이 간단합니다. 연결별 정보(상대 주소)를 만들 때 넣을 수 있습니다.
- **대가:** 타입 층이 하나 늘고 에러 메시지가 어려워집니다.

## Dependency Injection (Medium)
- **해법:** `tokio/runtime/driver.rs:47-55`는 `Cfg`를 받아 부품을 조립합니다. axum은 `State<T>`로 DB pool 같은 의존성을 핸들러에 넘깁니다(`axum/extract/state.rs:301`).
- **왜:** ⚖️ 전역 변수 대신 타입으로 주면 테스트에서 바꿔 끼울 수 있습니다. `State`를 안 넣으면 컴파일이 실패합니다(→ 04 Typestate).
- **대가:** 상태 타입 파라미터가 시그니처를 따라다닙니다.

## Object Pool (Medium, 변형)
- **해법:** blocking pool은 스레드를 상한까지 만들고 유휴 시간 동안 재사용합니다(`tokio/runtime/blocking/pool.rs:77-100`). mpsc는 다 읽은 블록을 재활용합니다(`sync/mpsc/list.rs:200`).
- **왜:** ⚖️ 스레드 생성과 반복 할당은 비쌉니다. 상한은 blocking 작업이 폭주할 때의 안전장치입니다.
- **주의:** "빌리고 반납하는" 정석 객체 풀 API는 아닙니다.

## Abstract Factory (Medium, 변형)
- **해법:** `Serializer`의 연관 타입 `SerializeSeq`, `SerializeMap`, `SerializeStruct`(`serde_core/ser/mod.rs:355-409`)
- **왜:** 🔒 JSON의 배열 작성기와 JSON의 객체 작성기는 짝이 맞아야 합니다. 연관 타입은 이 짝을 컴파일 타임에 묶습니다.
- **비교:** 교과서는 런타임 객체를 만들지만 여기서는 **타입의 묶음**을 고릅니다.

## Prototype (Medium, 변형)
- **해법:** `Handler: Clone`(`axum/handler/mod.rs:148`), `broadcast::Receiver::resubscribe`(`tokio/sync/broadcast.rs:1424`)
- **왜:** 러스트에서는 `Clone` trait이 언어 차원의 Prototype입니다. 별도 패턴이 필요한 경우는 `dyn Trait`을 복제할 때(`clone_box`)뿐입니다.

## 연습문제
1. (서술) tokio가 `Runtime::new(config)` 대신 Builder를 쓰는 이유를 제약과 선택으로 나눠 설명하세요.
2. (판단) 설정값이 `host`, `port` 두 개뿐인 클라이언트에 Builder를 쓰겠습니까?
3. (서술) 런타임은 thread-local인데 시그널 레지스트리는 전역인 이유는 무엇입니까?
4. (코드) 중첩 `enter`를 흉내 내는 guard를 `thread_local!`과 `Drop`으로 작성하세요.

## 해답
1. 제약: 기본 인자·오버로딩 없음. 선택: 값 검사, 비공개 필드, 실패 가능한 `build`.
2. 아니요. 둘 다 필수라 생성자가 누락을 컴파일 타임에 막습니다. 옵션이 늘면 그때 도입합니다.
3. 런타임은 여러 개 존재할 수 있고, 시그널 처리는 프로세스 단위 자원입니다.
4. 핵심: 생성 시 이전 값을 `replace`로 저장, `Drop`에서 복원. 순서 위반은 depth 비교로 검출.
