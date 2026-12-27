# 03. Builder

> 복잡한 객체를 단계별로 만듭니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

<!-- concept-notes -->

---

# 1부. 기본 개념

## 의도
복잡한 객체를 **단계별로** 만듭니다. 만드는 절차와 결과물의 표현을 분리해, 같은 절차로 다른 결과를 만들 수 있게 합니다.

## 문제
리포트에 제목과 본문만 있을 때는 함수로 충분합니다. 작성자, 날짜, 태그, 서명 같은 선택 항목이 붙기 시작하면 두 가지 길이 모두 막힙니다.

```rust
// 길 1: 인자를 계속 늘린다. 대부분 None이고 순서를 외워야 한다.
report("주간 보고", "본문", None, None, Some("ops"), None, false);

// 길 2: 조합마다 함수를 만든다. 선택 항목이 n개면 최대 2ⁿ개.
report_with_author(..); report_with_tags(..); report_with_author_and_tags(..);
```

상속이 있는 언어에서는 길 2가 "하위 클래스 폭발"로 나타납니다.

## 해결책
객체를 **만드는 일**을 객체 밖의 builder로 옮깁니다. 호출자는 필요한 단계만 부르고 마지막에 완성품을 받습니다.

```rust
ReportBuilder::new().title("주간 보고").body("본문").build()?;
```

## 구조 (GoF 원형)

```mermaid
classDiagram
    class Director {
        +construct(builder)
    }
    class Builder {
        <<trait>>
        +step_a()
        +step_b()
    }
    class ConcreteBuilderA {
        +finish() ProductA
    }
    class ConcreteBuilderB {
        +finish() ProductB
    }
    Director --> Builder : 순서대로 호출
    Builder <|.. ConcreteBuilderA
    Builder <|.. ConcreteBuilderB
    ConcreteBuilderA --> ProductA : 생성
    ConcreteBuilderB --> ProductB : 생성
```

| 참여자 | 책임 |
|---|---|
| Builder | 만드는 단계를 선언 |
| Concrete Builder | 단계를 실제로 구현하고 결과를 내놓음 |
| Product | 완성된 객체 |
| Director (선택) | 단계를 **어떤 순서로** 부를지 앎 |
| Client | builder를 고르고 결과를 받음 |

### 원형을 러스트로
같은 순서(`cabin`)로 **집**과 **견적**이라는 서로 다른 결과를 만듭니다.

```rust
// 만드는 단계의 약속
trait HouseBuilder {
    type Output;
    fn walls(&mut self, count: u8);
    fn roof(&mut self);
    fn finish(self) -> Self::Output;
}

// 표현 1: 실제 집(설명 문자열)
#[derive(Default)]
struct House(Vec<String>);
impl HouseBuilder for House {
    type Output = String;
    fn walls(&mut self, count: u8) { self.0.push(format!("벽 {count}개")); }
    fn roof(&mut self) { self.0.push("지붕".into()); }
    fn finish(self) -> String { self.0.join(", ") }
}

// 표현 2: 같은 단계로 만드는 견적
#[derive(Default)]
struct Estimate(u32);
impl HouseBuilder for Estimate {
    type Output = u32;
    fn walls(&mut self, count: u8) { self.0 += u32::from(count) * 100; }
    fn roof(&mut self) { self.0 += 500; }
    fn finish(self) -> u32 { self.0 }
}

// Director: 순서만 안다
fn cabin<B: HouseBuilder>(mut builder: B) -> B::Output {
    builder.walls(4);
    builder.roof();
    builder.finish()
}

fn main() {
    assert_eq!(cabin(House::default()), "벽 4개, 지붕");
    assert_eq!(cabin(Estimate::default()), 900);
}
```

### 주의: 두 가지 "Builder"
| | GoF Builder | 러스트에서 흔한 Builder (fluent) |
|---|---|---|
| 목적 | 같은 절차, **다른 표현** | **선택 설정**이 많은 객체를 읽기 쉽게 생성 |
| trait·Director | 있음 | 대개 없음 (Director 역할은 함수) |
| 예 | 위의 `HouseBuilder` | 이 챕터의 `ReportBuilder`, tokio `Builder` |

둘을 섞어 가르치면 "trait이 없는데 왜 Builder인가?"라는 혼란이 생깁니다.

## 도입 판단 기준

> 업계 공통의 표준은 없습니다. 아래 숫자 "3"은 팀이 합의해 정하는 선입니다.

**필수** (하나라도 해당하면 공개 `new(a, b, ..)` 대신 Builder)
- 선택 설정이 3개 이상
- 공개 라이브러리 API이고 설정이 앞으로 늘어남(인자 추가는 모든 호출자를 깨뜨림)
- 함께 검사해야 하는 규칙이 있고 선택 설정도 있음

**권장** (리뷰에서 판단)
- 같은 타입의 인자가 나란히 있음. 필수값뿐이라면 newtype이 먼저입니다.
- `bool`이나 `None`이 호출부에 늘어섬. enum으로 풀 수 있는지 먼저 봅니다.
- 같은 절차로 여러 표현을 만듦(GoF 형)

**쓰지 않음**
- 필수 필드만 2~3개: 생성자가 누락을 컴파일 때 잡습니다.
- 모든 필드를 공개해도 되고 검증이 없음: `Default`와 `..Default::default()`

**코드로 강제하기**
- 필드를 비공개로 두고 공개 생성자를 만들지 않음
- 필수값은 시작 인자(`builder(method, url)`), 선택값은 setter. 더 엄격해야 하면 Typestate
- 값 검증은 `build()`가 `Result`로 반환
- CI에서 `cargo clippy -- -D warnings`

**참고할 외부 수치**
| 출처 | 내용 |
|---|---|
| Effective Java 항목 2 | 매개변수가 4개 이상쯤이면 Builder를 고려 (Java 권고) |
| Clippy `too_many_arguments` | 기본값으로 7개를 넘으면 경고 (Builder를 요구하지는 않음) |
| Clippy `fn_params_excessive_bools` | 기본값으로 `bool` 3개를 넘으면 경고 (pedantic) |

## 구현 방법
1. 완성품(Product)의 필드를 비공개로 둡니다. 그래야 builder가 유일한 생성 통로가 됩니다.
2. builder에 선택 필드는 기본값, 필수 필드는 `Option`으로 둡니다.
3. setter가 builder를 돌려주게 합니다(`self` 또는 `&mut self`).
4. `build`에서 검증하고, 실패할 수 있으면 `Result`를 돌립니다.
5. (GoF 형) 단계를 trait으로 뽑고, 순서가 반복되면 Director 함수를 만듭니다.

## 장단점
| 장점 | 단점 |
|---|---|
| 호출부만 읽어도 값의 뜻이 보임 | 타입과 코드가 늘어남 |
| 선택 항목 추가가 기존 호출을 깨지 않음 | 필수값 누락이 실행 중에 드러남 |
| 검증이 한곳에 모임 | 필드가 두 벌(builder와 product) |

## 다른 패턴과의 관계
- **Factory Method**: "어떤 타입"을 고름. Builder는 "어떻게 조립"할지.
- **Abstract Factory**: 제품군을 즉시 반환. Builder는 여러 단계를 거친 뒤 반환.
- **Composite**: 복잡한 트리를 단계적으로 조립할 때 함께 씀.
- **Typestate**: 단계 누락을 컴파일 오류로 바꾸고 싶을 때 결합.

참고: [Refactoring.Guru — 빌더 패턴](https://refactoring.guru/ko/design-patterns/builder)

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

경로는 `~/.cargo/registry/src/*/` 아래입니다. **"원리"는 코드를 읽고 해석한 것**이며, 📄만 원본 문서에 적힌 내용입니다.

## 사례 1. tokio 런타임 Builder: 설정이 수십 개
`tokio-1.54.1/src/runtime/builder.rs`

```rust
pub struct Builder {            // :55
    kind: Kind,                 // CurrentThread | MultiThread
    enable_io: bool,
    enable_time: bool,
    worker_threads: Option<usize>,
    max_blocking_threads: usize,
    // ... 스레드 이름, 훅 콜백, 스케줄링 조정값 등
}

pub fn worker_threads(&mut self, val: usize) -> &mut Self {   // :586
    assert!(val > 0, "Worker threads cannot be set to 0");
    self.worker_threads = Some(val);
    self
}

pub fn build(&mut self) -> io::Result<Runtime> {              // :1150
    match &self.kind {
        Kind::CurrentThread => self.build_current_thread_runtime(),
        Kind::MultiThread => self.build_threaded_runtime(),
    }
}
```
(feature 게이트 속성은 생략)

| 구현 선택 | 원리 |
|---|---|
| `new_current_thread()` / `new_multi_thread()` 두 입구(:278, :293) | 가장 중요한 결정은 먼저, 빠뜨릴 수 없게 받습니다. |
| `new`에서 모든 필드에 기본값(:302-376) | 사용자는 **다른 것만** 말하면 됩니다. |
| `Option<usize>`인 `worker_threads` | "지정 안 함"과 "값을 지정함"을 구분해, 기본값을 나중에 정할 수 있습니다. |
| setter가 `&mut self` | 조건부 설정(`if x { b.worker_threads(4); }`)이 자연스럽습니다. |
| `build(&mut self)` | builder를 소비하지 않아 같은 설정으로 다시 만들 수 있습니다. |
| 0은 `assert!`, OS 실패는 `Result` | 코드의 실수는 즉시 중단, 환경 문제는 호출자가 처리하도록 나눈 것으로 읽힙니다. |
| `enable_all()`(:398) | 📄 `enable_io`와 `enable_time`의 단축이며, 앞으로 추가되는 구성 요소도 포함합니다. |
| 하나의 builder에서 `match kind`로 분기 | 설정은 공통이고 조립 방법만 둘입니다. 구현이 둘뿐이라 trait 없이 `match`를 씁니다. |

## 사례 2. http 요청 Builder: 에러를 미뤘다가 한 번에
`http-1.6.0/src/request.rs`

```rust
pub struct Builder {
    inner: Result<Parts>,       // :186  성공 상태 또는 "첫 번째 에러"
}

pub fn header<K, V>(self, key: K, value: V) -> Builder {      // :899 (경계 생략)
    self.and_then(move |mut head| {
        let name = key.try_into().map_err(Into::into)?;
        let value = value.try_into().map_err(Into::into)?;
        head.headers.try_append(name, value)?;
        Ok(head)
    })
}

pub fn body<T>(self, body: T) -> Result<Request<T>> {         // :1034
    self.inner.map(move |head| Request { head, body })
}
```

**원리:** 헤더 이름이 잘못될 수 있으니 `header`는 실패할 수 있습니다. 그런데 `header`가 `Result`를 돌려주면 체인마다 `?`를 써야 합니다. 그래서 에러를 builder **안에 보관**하고, 이후 단계는 건너뛰며, 마지막 `body`에서 한 번만 확인합니다.

```rust
let request = Request::builder()
    .header("Accept", "text/html")
    .header("잘못된 이름", "x")   // 여기서 에러가 저장됨
    .body(())?;                  // 여기서 한 번에 보고
```

**대가:** 어느 단계에서 실패했는지 호출 위치로는 알 수 없습니다.
**배울 점:** `build`를 꼭 `build`라고 부를 필요는 없습니다. 마지막에 반드시 필요한 `body`가 완성 단계를 겸합니다.

## 사례 3. tower ServiceBuilder: 단계마다 타입이 바뀜
`tower-0.5.3/src/builder/mod.rs`

```rust
pub struct ServiceBuilder<L> {   // :106
    layer: L,
}

pub fn layer<T>(self, layer: T) -> ServiceBuilder<Stack<T, L>> {   // :132
    ServiceBuilder { layer: Stack::new(layer, self.layer) }
}
```

**원리:** 여기서 조립하는 것은 값 설정이 아니라 **타입의 층**입니다. layer를 하나 더할 때마다 결과 타입이 달라지므로 `&mut self`로는 표현할 수 없고, `self`를 소비해 새 타입을 돌려줘야 합니다. 대신 `dyn` 없이 조합이 컴파일 타임에 확정됩니다.

## 비교: 무엇이 설계를 갈랐나

| | 이 챕터 `ReportBuilder` | tokio | http | tower |
|---|---|---|---|---|
| setter | `self` | `&mut self` | `self` | `self` (타입 변경) |
| 에러 | `build`에서 검증 | setter는 panic, `build`는 `io::Result` | 저장했다가 마지막에 | 조립 자체는 실패 없음 |
| 핵심 압력 | 필수값 검증 | 많은 선택 설정 | 단계마다 실패 가능 | 조합이 타입에 드러남 |

### `self`와 `&mut self` 직접 비교
```rust
#[derive(Default)]
struct Consuming { workers: usize }
impl Consuming {
    fn workers(mut self, n: usize) -> Self { self.workers = n; self }
}
#[derive(Default)]
struct ByRef { workers: usize }
impl ByRef {
    fn workers(&mut self, n: usize) -> &mut Self { self.workers = n; self }
    fn build(&mut self) -> usize { self.workers }
}
fn main() {
    let tuned = true;
    // self 방식: 조건부 설정은 다시 대입해야 한다
    let mut a = Consuming::default();
    if tuned { a = a.workers(4); }
    // &mut self 방식: 그냥 호출하면 되고, build를 여러 번 부를 수 있다
    let mut b = ByRef::default();
    if tuned { b.workers(4); }
    assert_eq!((a.workers, b.build(), b.build()), (4, 4, 4));
}
```

### 토론
1. `ReportBuilder`를 `&mut self` 방식으로 바꾸면 `build`는 `String`을 어떻게 가져와야 합니까? (`clone` 또는 `take`의 대가)
2. `ReportBuilder`의 setter가 실패할 수 있게 되면 http 방식과 즉시 `Result` 중 무엇을 고르겠습니까?

---

# 3부. 이 챕터 실습과 복습

<!-- study-notes -->



## 한 줄 핵심
**설정을 단계적으로 모으고 `build()`에서 한 번에 검증한다.**

## 코넬 노트
### Q. `report(title, body)`의 약점은?
- 둘 다 `&str`이라 **순서를 바꿔 넣어도** 컴파일됩니다.
- 선택 항목이 늘면 인자 목록이 길어집니다.

### Q. 체이닝은 어떻게 동작하는가?
```rust
pub fn title(mut self, title: impl Into<String>) -> Self {
    self.title = Some(title.into());
    self
}
```
- `self`를 **값으로 받아 돌려줍니다**. 빌려 온 참조를 관리할 필요가 없습니다.

### Q. 검증은 어디서 하는가?
- `build()`만이 `Report`를 만듭니다. 필드가 비공개라 다른 길이 없습니다.
- 없거나 공백뿐이면 `MissingTitle` / `MissingBody`.
- 둘 다 없으면 `MissingTitle`이 먼저입니다(검사 순서).

### Q. 왜 `Option<String>`인가?
- "아직 안 넣음"과 "빈 문자열을 넣음"을 내부에서 구분해 담습니다.

## 핵심 용어
- **불변식**: 생성된 `Report`는 항상 제목과 본문이 비어 있지 않음

## 요약
Builder는 긴 생성자를 읽기 쉬운 호출로 바꾸고, 검증을 한 곳에 모읍니다. 다만 필수값 누락은 실행해야 드러납니다. 컴파일 때 막으려면 [Typestate](../../04-rust-native/02-typestate/README.md)를 씁니다.

## 파인만식 설명
주문서를 한 칸씩 채우고, 제출 창구에서 빠진 칸을 확인합니다.
**자주 헷갈리는 점:** setter가 있다고 Builder가 아닙니다. **완성 전과 후의 타입이 다른 것**이 핵심입니다.

## 언제 쓰지 말 것
필드 2~3개가 모두 필수라면 `new(a, b)`가 누락을 컴파일 때 잡습니다.

## 암기 카드
<details><summary>Q. 러스트에서 Builder가 흔한 언어적 이유는?</summary>기본 인자와 메서드 오버로딩이 없음</details>
<details><summary>Q. <code>build(self)</code>가 <code>self</code>를 소비하면?</summary>같은 builder를 다시 쓸 수 없음</details>
<details><summary>Q. <code>body("   ")</code>의 결과는?</summary><code>Err(MissingBody)</code></details>

## 강의용 실무 예제: DB 연결 풀 설정

[`examples/db_pool_config.rs`](examples/db_pool_config.rs)는 출력이 있는 예제입니다. 실제 DB에는 연결하지 않습니다.

```sh
cargo run -p builder --example builder-example
```

| 장면 | 보여 주는 것 | 던질 질문 |
|---|---|---|
| 문제(주석) | `new(url, 10, 2, ..)`의 모호함 | 10과 2를 바꾸면 누가 알려 주나? |
| 1. 기본값 | 필수값은 `builder(url)`, 나머지는 기본값 | url을 왜 setter로 두지 않았나? |
| 2. 순서 무관 | `min_idle`을 `max`보다 먼저 설정 | 검사를 setter에 넣었다면 어떻게 되나? |
| 3. 조건부 설정 | `self` 방식의 재대입, Director 함수 | `&mut self`였다면 코드가 어떻게 바뀌나? |
| 4. 거절 | 필드 간 규칙과 구분 가능한 오류 | `String` 오류였다면 호출자는 무엇을 잃나? |

**라이브 코딩 제안:** `PoolConfig`만 남기고 시작해 ① 생성자 → ② 옵션 추가로 깨뜨리기 → ③ Builder 도입 → ④ 규칙 추가 순으로 진행합니다.

## 실습 순서

1. `cargo run -p builder --example builder-example`을 실행하기 전에 출력을 예상합니다.
2. 예제의 검증 규칙을 하나 바꾸고 결과를 확인합니다.
3. `src/lib.rs`를 읽고 `cargo test -p builder`로 계약을 확인합니다.
4. [`exercise/`](exercise/)의 TODO를 구현합니다.

## 강의 진행안 (50분)

| 시간 | 활동 |
|---|---|
| 5분 | 단서 질문만 보여 주고 답을 예상하기 |
| 10분 | 위치 인자 생성자를 보여 주고 변경 요구 던지기 |
| 15분 | 패턴 코드와 비교하며 코넬 노트 정리 |
| 10분 | 토론: 필수값 누락을 컴파일 때 잡으려면 어떻게 바꿔야 하는가? |
| 10분 | 암기 카드로 확인, 연습 과제 안내 |

**복습:** 당일 → 1일 뒤 → 1주 뒤에 오른쪽 답을 가리고 단서 질문에 말로 답해 봅니다.
