# 06. Dependency Injection

> 필요한 것을 안에서 만들지 말고 밖에서 받습니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
업무 로직과 외부 자원을 분리해 바꿔 끼울 수 있게 합니다.

## 문제
가입 로직이 시계와 메일 서버를 직접 쓰면, 만료 시각을 검증할 수 없고 테스트가 진짜 메일을 보냅니다.

## 해결책
`Clock`과 `Mailer`를 생성자로 받습니다. 테스트는 고정 시계와 기록용 메일함을 넣습니다.

## 구조

```mermaid
classDiagram
    SignupService --> Clock
    SignupService --> Mailer
    Clock <|.. FixedClock
    Mailer <|.. Outbox
    Mailer <|.. BrokenMailer
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 외부 시스템(네트워크·DB·시계·난수)에 의존하는 로직을 테스트해야 함

**권장** (리뷰에서 판단)
- 환경마다 구현이 다름
- 모듈이 상위 계층을 알게 되는 의존 방향 문제가 있음

**쓰지 않음**
- 순수 계산
- 표준 라이브러리 값 타입
- 바꿀 일도 대체할 일도 없음

**코드로 강제하기**
- 생성자에서만 의존성을 받고 내부에서 `new`하지 않음

## 구현 방법
1. 통제할 수 없는 것(시간·네트워크·난수)을 찾는다
2. 최소한의 trait으로 만든다
3. 생성자에서 받는다
4. 조립은 `main`에서 한다

## 장단점

**장점**
- 장애 상황을 재현 가능
- 의존성이 시그니처에 보임

**단점**
- 타입 파라미터가 퍼짐
- trait이 늘어남

## 다른 패턴과의 관계
- 주입하는 것은 대개 Strategy
- 전역 Singleton의 대안

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. axum의 State
`axum-0.8.9/src/extract/state.rs:303`

```rust
impl<OuterState, InnerState> FromRequestParts<OuterState> for State<InnerState>
where
    InnerState: FromRef<OuterState>,
    OuterState: Send + Sync,
{
    type Rejection = Infallible;
    async fn from_request_parts(
        _parts: &mut Parts,
        state: &OuterState,
    ) -> Result<Self, Self::Rejection> {
        let inner_state = InnerState::from_ref(state);
        Ok(Self(inner_state))
```

**왜 이렇게 만들었나**
- 핸들러가 전역을 읽지 않고 필요한 상태를 인자로 선언합니다.
- `FromRef`로 큰 앱 상태에서 필요한 조각만 꺼냅니다. 핸들러는 전체 구조를 몰라도 됩니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/signup_service.rs`](examples/signup_service.rs)

```sh
cargo run -p dependency-injection --example dependency-injection-example
```

| 볼 것 | 던질 질문 |
|---|---|
| `FixedClock(1_000)` | 진짜 시계였다면 무엇을 assert할 수 있나? |
| `BrokenMailer` | 이 상황을 실제 서버로 만들려면? |
| `impl Mailer for &Outbox` | 왜 참조에 구현했나? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p dependency-injection`로 라이브러리 계약을 확인합니다.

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
**필요한 것을 안에서 만들지 말고 밖에서 받는다.**

### 코넬 노트
#### Q. 주입은 어떻게 하는가?
```rust
pub struct Notifier<S: NotificationSender> { sender: S }
impl<S: NotificationSender> Notifier<S> {
    pub fn new(sender: S) -> Self { Self { sender } }
}
```
- 생성자 주입입니다. 컨테이너가 필요 없습니다.

#### Q. `impl NotificationSender for &S`는 왜 있는가?
- 소유권을 넘기지 않고 **빌려서** 주입할 수 있습니다. 테스트가 기록용 sender를 만든 뒤 나중에 들여다볼 수 있습니다.

#### Q. 제네릭과 `Box<dyn>` 중 무엇을?
- 제네릭: 정적 디스패치, 타입 파라미터가 전파됨
- `Box<dyn>`: 실행 중 교체, 타입이 단순

### 요약
DI는 패턴이라기보다 **의존 방향을 드러내는 습관**입니다. 러스트에서는 trait과 생성자만으로 충분합니다.

### 파인만식 설명
전등에 건전지를 납땜하지 않고 끼우는 칸을 만듭니다. 시험할 때는 측정기를 끼웁니다.

### 언제 쓰지 말 것
바꿀 일도 가짜로 대체할 일도 없는 순수 계산까지 주입하면 코드만 복잡해집니다.

### 암기 카드
<details><summary>Q. 생성자 주입의 장점은?</summary>필요한 의존성이 시그니처에 드러남</details>
<details><summary>Q. <code>?Sized</code>가 허용하는 것은?</summary><code>&dyn NotificationSender</code>도 받기</details>
