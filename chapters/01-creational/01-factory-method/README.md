# 01. Factory Method

> 흐름은 그대로 두고 "무엇을 만들지"만 바꿉니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
객체를 만드는 지점을 교체 가능하게 만들어, 사용하는 코드가 구체 타입을 모르게 합니다.

## 문제
보고서 내보내기 함수가 `Csv`를 직접 만들면, Markdown을 더할 때 합계 계산 같은 공통 흐름까지 복사하게 됩니다.

## 해결책
생성만 `create_writer`라는 메서드로 분리하고, 공통 흐름 `export`는 그 결과를 계약으로만 씁니다.

## 구조

```mermaid
classDiagram
    class Exporter {
        <<trait>>
        +create_writer() Writer
        +export(rows) String
    }
    class Writer {
        <<trait>>
        +row()
        +finish()
    }
    Exporter <|.. CsvExporter
    Exporter <|.. MarkdownExporter
    Exporter ..> Writer : 생성해 사용
    Writer <|.. Csv
    Writer <|.. Markdown
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 호출자가 구체 타입을 알 수 없거나 알면 안 됨(라이브러리 확장점, 플러그인)
- 프레임워크가 필요한 시점마다 객체를 만들어야 함

**권장** (리뷰에서 판단)
- 종류에 따라 생성 코드를 고르는 분기가 2곳 이상
- 생성에 준비 작업이 따름

**쓰지 않음**
- 종류가 닫혀 있음: `enum`
- 만드는 타입이 하나: `new`

**코드로 강제하기**
- 구체 타입을 비공개로 두고 팩토리 trait만 공개

## 구현 방법
1. 제품의 공통 계약을 정한다
2. 생성 메서드를 가진 창조자 계약을 만든다
3. 공통 흐름은 창조자의 기본 메서드에 둔다
4. 종류마다 창조자를 구현한다

## 장단점

**장점**
- 새 형식을 기존 흐름 수정 없이 추가
- 생성 코드가 한곳에 모임

**단점**
- 타입이 두 배로 늘어남
- 종류가 적으면 과함

## 다른 패턴과의 관계
- 여러 제품을 짝으로 만들면 Abstract Factory
- 조립 단계가 많으면 Builder
- 흐름의 뼈대를 둔다는 점은 Template Method와 같다

참고: [Refactoring.Guru](https://refactoring.guru/ko/design-patterns/factory-method)

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tower의 MakeService
`tower-0.5.3/src/make/make_service.rs:21`

```rust
pub trait MakeService<Target, Request>: Sealed<(Target, Request)> {
    type Response;
    type Error;
    type Service: Service<Request, Response = Self::Response, Error = Self::Error>;
    type MakeError;
    type Future: Future<Output = Result<Self::Service, Self::MakeError>>;
    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::MakeError>>;
    fn make_service(&mut self, target: Target) -> Self::Future;
    fn into_service(self) -> IntoService<Self, Request>
    where
        Self: Sized,
    {
        IntoService {
            make: self,
```

**왜 이렇게 만들었나**
- 서버는 연결이 올 때마다 새 service가 필요하지만 구체 타입은 몰라야 합니다.
- `Service::call`이 `&mut self`라 연결마다 자기 인스턴스를 갖는 편이 간단합니다.
- 만드는 일 자체가 비동기일 수 있어 future를 돌려줍니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/export_job.rs`](examples/export_job.rs)

```sh
cargo run -p factory-method --example factory-method-example
```

| 볼 것 | 던질 질문 |
|---|---|
| `export`에 형식 이름이 없음 | 합계 규칙을 바꾸면 몇 곳을 고치나? |
| `Box<dyn Writer>` | 연관 타입으로 바꾸면 무엇이 달라지나? |
| `finish(self: Box<Self>)` | 왜 `&self`가 아닌가? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p factory-method`로 라이브러리 계약을 확인합니다.

## 강의 진행안 (50분)

| 시간 | 활동 |
|---|---|
| 10분 | 1부의 문제를 제시하고 학생이 먼저 해법을 말하기 |
| 10분 | 해결책과 구조, 도입 판단 기준 |
| 15분 | 강의 예제 실행과 질문 |
| 10분 | 2부 오픈소스 한 사례 |
| 5분 | 암기 카드 |

## 복습 노트: `src/lib.rs`

### 한 줄 핵심
**무엇을 만들지는 팩토리가 정하고, 호출자는 `Notification` 계약만 쓴다.**

### 코넬 노트
#### Q. 패턴의 구성 요소는?
- 제품 계약 `Notification::deliver`
- 생성 계약 `NotificationFactory::create -> Box<dyn Notification>`
- 구현 `EmailFactory`, `SmsFactory`

#### Q. 왜 `Box<dyn Notification>`인가?
- 팩토리마다 만드는 타입이 다른데 반환 타입은 하나여야 합니다.
- 러스트는 크기를 모르는 `dyn Trait`을 값으로 반환할 수 없어 `Box`가 필요합니다.

#### Q. 왜 제품이 `String`을 소유하는가?
- `message.to_owned()`로 복사하므로 호출자의 임시 문자열이 사라져도 안전합니다.
- 수명 매개변수가 계약에 퍼지지 않습니다.

### 핵심 용어
- **제품(Product)**: 생성되는 객체의 계약
- **창조자(Creator)**: 생성 메서드를 가진 계약

### 요약
팩토리 메서드는 "생성"을 교체 가능한 지점으로 만듭니다. 호출자는 구체 타입을 몰라도 됩니다. 대가는 힙 할당과 타입 증가입니다.

### 파인만식 설명
식당에서 "점심 주세요" 하면 지점마다 다른 메뉴가 나오지만, 먹는 방법은 같습니다.
**자주 헷갈리는 점:** `new()`를 감싼 함수 하나는 팩토리 메서드가 아닙니다. **생성자 쪽이 교체 가능해야** 합니다.

### 언제 쓰지 말 것
종류가 고정이면 `enum Notification { Email(String), Sms(String) }`가 더 짧고 `match` 누락을 잡아 줍니다.

### 암기 카드
<details><summary>Q. 팩토리 메서드가 교체하는 것은?</summary>어떤 구체 타입을 만들지</details>
<details><summary>Q. <code>dyn</code> 제품을 반환할 때 필요한 것은?</summary><code>Box</code> 같은 포인터</details>
<details><summary>Q. 새 채널 추가 시 고칠 곳은?</summary>새 제품과 팩토리를 추가. 기존 구현은 그대로</details>
