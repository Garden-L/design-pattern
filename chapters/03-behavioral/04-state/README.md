# 04. State

> 상태에 따라 할 수 있는 일이 달라집니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
상태별 동작을 분리하고 전이를 명확히 합니다.

## 문제
`paid`, `shipped` 같은 bool 여러 개는 "배송됐는데 결제 안 됨" 같은 불가능한 조합을 만듭니다.

## 해결책
상태를 데이터를 가진 enum으로 만들고, 전이 함수가 허용되지 않는 요청을 거부합니다.

## 구조

```mermaid
stateDiagram-v2
    [*] --> Created
    Created --> Paid : 결제
    Paid --> Shipped : 발송
    Created --> Cancelled : 취소
    Paid --> Cancelled : 취소
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 잘못된 전이가 **데이터 손상이나 금전 사고**가 됨

**권장** (리뷰에서 판단)
- `bool` 플래그가 2개 이상으로 상태를 표현함

**쓰지 않음**
- 상태가 2개이고 전이 제한이 없음

**코드로 강제하기**
- 상태 필드를 비공개로 하고 전이 메서드만 제공
- `match`에서 `_` 사용을 피해 새 상태 누락을 잡음

## 구현 방법
1. 상태를 나열한다
2. 상태별 데이터를 변형에 둔다
3. 전이 함수를 한곳에 둔다
4. 거부할 때 원래 상태를 돌려준다

## 장단점

**장점**
- 불가능한 조합 제거
- 새 상태를 컴파일러가 알려줌

**단점**
- 상태가 많으면 match가 커짐

## 다른 패턴과의 관계
- Typestate는 컴파일 타임, State는 런타임
- Strategy는 밖에서 교체

참고: [Refactoring.Guru](https://refactoring.guru/ko/design-patterns/state)

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tokio task의 상태 전이
`tokio-1.54.1/src/runtime/task/state.rs:117`

```rust
pub(super) fn transition_to_running(&self) -> TransitionToRunning {
    self.fetch_update_action(|mut next| {
        let action;
        assert!(next.is_notified());
        if !next.is_idle() {
            next.ref_dec();
            if next.ref_count() == 0 {
                action = TransitionToRunning::Dealloc;
            } else {
                action = TransitionToRunning::Failed;
            }
        } else {
            next.set_running();
            next.unset_notified();
            if next.is_cancelled() {
                action = TransitionToRunning::Cancelled;
            } else {
                action = TransitionToRunning::Success;
            }
        }
        (action, Some(next))
    })
```

**왜 이렇게 만들었나**
- 여러 스레드가 동시에 바꾸므로 상태를 원자적 비트로 두고 전이를 메서드로만 허용합니다.
- 결과를 enum으로 돌려줘 호출자가 모든 경우를 처리합니다.
- 비트 압축은 성능 때문입니다. 업무 코드라면 enum이 읽기 쉽습니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/order_lifecycle.rs`](examples/order_lifecycle.rs)

```sh
cargo run -p state --example state-example
```

| 볼 것 | 던질 질문 |
|---|---|
| `Rejected(Order)` | 왜 주문을 돌려주는가? |
| `_` 없는 match | 상태를 더하면? |
| 송장 번호 | 왜 `Shipped` 안에 있나? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p state`로 라이브러리 계약을 확인합니다.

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
**가능한 상태를 enum으로 닫고, 허용된 전이만 만든다.**

### 코넬 노트
#### Q. 전이표는?
| 현재 \ 동작 | `Place` | `Ship` |
|---|---|---|
| `Draft` | `Placed` | 오류 |
| `Placed` | 오류 | `Shipped` |
| `Shipped` | 오류 | 오류 |

#### Q. 왜 `self`를 값으로 받는가?
- `OrderState`가 `Copy`라 새 상태를 **돌려줍니다**. 실패하면 호출자의 원래 값은 그대로입니다.

#### Q. 상태 객체(`Box<dyn State>`)와 비교하면?
- enum: 상태가 고정, `match` 누락을 컴파일러가 확인
- trait: 외부에서 상태 추가 가능, 할당 필요

### 요약
닫힌 상태 집합은 enum이 가장 단순합니다. 전이 규칙을 타입의 메서드로 모으면 규칙이 한곳에 있습니다.

### 파인만식 설명
신호등은 정해진 순서로만 바뀝니다.

### 암기 카드
<details><summary>Q. <code>Draft</code>에서 <code>ship()</code>은?</summary><code>Err(InvalidTransition)</code></details>
<details><summary>Q. 잘못된 전이를 컴파일 때 막으려면?</summary>Typestate</details>
