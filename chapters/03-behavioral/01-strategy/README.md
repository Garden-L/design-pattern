# 01. Strategy

> 알고리즘을 갈아 끼웁니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
같은 일을 하는 여러 방법을 캡슐화해 서로 교체할 수 있게 합니다.

## 문제
배송비 계산에 회원 등급·행사 조건이 늘면 `if`가 겹치고, 규칙 하나를 고치다 다른 규칙을 깨뜨립니다.

## 해결책
계산 규칙을 `ShippingPolicy`로 분리하고 `total_due`는 정책을 받아 쓰기만 합니다.

## 구조

```mermaid
classDiagram
    total_due ..> ShippingPolicy
    ShippingPolicy <|.. Flat
    ShippingPolicy <|.. FreeOver
    ShippingPolicy <|.. ByRegion
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 규칙을 **라이브러리 사용자가 제공**해야 함
- 실행 중 설정으로 규칙을 바꿔야 함

**권장** (리뷰에서 판단)
- 같은 규칙 분기가 2곳 이상
- 규칙이 3개 이상이고 계속 늘어남

**쓰지 않음**
- 규칙이 하나
- 닫힌 2개이고 한 곳에서만 분기: `if`/`enum`

**코드로 강제하기**
- 호출부는 `&dyn Trait` 또는 제네릭만 받음

## 구현 방법
1. 바뀌는 계산을 찾는다
2. 입력과 출력만 가진 trait을 만든다
3. 정책별로 구현한다
4. 선택은 호출하는 쪽에서 한다

## 장단점

**장점**
- 정책별 독립 테스트
- 실행 중 교체

**단점**
- 타입 증가
- 선택 코드는 어딘가에 남음

## 다른 패턴과의 관계
- State는 객체가 스스로 바꾸고 Strategy는 밖에서 고른다
- 간단하면 클로저로 충분
- Bridge는 양쪽이 확장

참고: [Refactoring.Guru](https://refactoring.guru/ko/design-patterns/strategy)

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tower의 재시도 정책
`tower-0.5.3/src/retry/policy.rs:46`

```rust
pub trait Policy<Req, Res, E> {
    type Future: Future<Output = ()>;
    fn retry(&mut self, req: &mut Req, result: &mut Result<Res, E>) -> Option<Self::Future>;
    fn clone_request(&mut self, req: &Req) -> Option<Req>;
}
```

**왜 이렇게 만들었나**
- 언제 다시 시도할지는 서비스마다 다릅니다. 재시도 실행 코드와 판단을 분리합니다.
- `clone_request`가 `Option`이라 다시 보낼 수 없는 요청을 표현할 수 있습니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/shipping_policy.rs`](examples/shipping_policy.rs)

```sh
cargo run -p strategy --example strategy-example
```

| 볼 것 | 던질 질문 |
|---|---|
| `FreeOver`의 경계값 | 정확히 50,000원이면? |
| `&dyn ShippingPolicy` | 제네릭과 무엇이 다른가? |
| 정책 목록 | 새 정책은 어디에 등록하나? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p strategy`로 라이브러리 계약을 확인합니다.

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
**바뀌는 규칙을 호출부에서 떼어 값으로 건넨다.**

### 코넬 노트
#### Q. `discounted: bool`의 문제는?
- 두 번째 규칙이 생기면 견적을 내는 **모든 호출부**에 분기가 늘어납니다.

#### Q. 구조는?
- 계약 `PricingStrategy::price(&Order) -> Money`
- 구현 `Regular`, `TenPercentOff`
- 사용 `price_with<S: PricingStrategy + ?Sized>(&S, &Order)`

#### Q. `?Sized`는 왜 있는가?
- `&dyn PricingStrategy`도 받기 위해서입니다. 정적·동적 디스패치를 호출자가 고릅니다.

#### Q. 할인 계산의 반올림은?
- `subtotal - subtotal / 10`: 정수 나눗셈이 0 방향으로 버립니다. 예: 99 → 99 − 9 = 90.

### 요약
Strategy는 "무엇을 할지"는 고정하고 "어떻게"를 교체합니다. 규칙이 닫혀 있으면 enum, 상태가 없으면 클로저도 좋습니다.

### 파인만식 설명
같은 목적지에 버스·지하철·택시 중 하나를 골라 갑니다.
**자주 헷갈리는 점:** State는 객체 **자신이** 다음 행동을 바꾸고, Strategy는 **호출자가** 고릅니다.

### 암기 카드
<details><summary>Q. 99원에 10% 할인하면?</summary>90</details>
<details><summary>Q. 새 규칙 추가 시 고칠 기존 코드는?</summary>없음 (선택하는 지점 제외)</details>
