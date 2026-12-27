# 05. 책임 연쇄 (Chain of Responsibility)

> 처리할 수 있는 담당자를 만날 때까지 넘깁니다.

> **현재 상태(2026-12-28):** `src/lib.rs`가 수정 중이라 `cargo test -p chain-of-responsibility`가 컴파일되지 않습니다. 아래 설계 명세가 목표이며, 강의 예제는 독립 실행 파일이라 동작합니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
요청 보낸 쪽과 처리하는 쪽을 분리하고, 처리기를 순서대로 연결합니다.

## 문제
결재 금액 규칙이 `if`에 쌓이면 직급이 추가될 때마다 모든 분기를 다시 확인해야 합니다.

## 해결책
처리기가 결정하면 끝내고, 못 하면 `Pass`로 다음에 넘깁니다. 아무도 처리하지 못하는 경우도 타입으로 둡니다.

## 구조

```mermaid
flowchart LR
    요청 --> 팀장 -->|Pass| 부장 -->|Pass| 임원 -->|Pass| 미처리
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 처리기를 **추가·재배열**해야 하고, 하나가 결정하면 뒤를 실행하면 안 됨

**권장** (리뷰에서 판단)
- 판단 규칙이 3개 이상이고 조건문이 계속 길어짐

**쓰지 않음**
- 모든 규칙을 실행해 합산함: 목록 순회·점수화
- 순서가 고정된 2단계

**코드로 강제하기**
- 순서를 조립하는 곳을 한 곳으로 함
- "아무도 처리 못 함"을 타입으로 표현

## 구현 방법
1. 처리기 계약을 정한다
2. 결정과 넘김을 enum으로 나눈다
3. 순서를 한곳에서 조립한다
4. 미처리 결과를 정의한다

## 장단점

**장점**
- 처리기 추가·재배열
- 조기 종료

**단점**
- 처리되지 않을 수 있음
- 흐름 추적이 어려움

## 다른 패턴과의 관계
- Decorator는 모두 통과하는 것이 보통
- Strategy는 하나를 고름

참고: [Refactoring.Guru](https://refactoring.guru/ko/design-patterns/chain-of-responsibility)

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. axum Router의 fallback
`axum-0.8.9/src/routing/mod.rs:417`

```rust
pub(crate) fn call_with_state(&self, req: Request, state: S) -> RouteFuture<Infallible> {
    let (req, state) = match self.inner.path_router.call_with_state(req, state) {
        Ok(future) => return future,
        Err((req, state)) => (req, state),
    };
    let (req, state) = match self.inner.fallback_router.call_with_state(req, state) {
        Ok(future) => return future,
        Err((req, state)) => (req, state),
    };
    self.inner
        .catch_all_fallback
        .clone()
        .call_with_state(req, state)
}
```

**왜 이렇게 만들었나**
- 경로 라우터가 처리하지 못한 요청을 `Err`로 돌려주면 fallback이 이어받습니다.
- 넘길 때 요청의 소유권을 되돌려 받아 복사가 없습니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/expense_approval.rs`](examples/expense_approval.rs)

```sh
cargo run -p chain-of-responsibility --example chain-of-responsibility-example
```

| 볼 것 | 던질 질문 |
|---|---|
| `Decision::Pass` | `Option`으로 충분한가? |
| 처리기 순서 | 바꾸면 어떤 요청의 결과가 달라지나? |
| 마지막까지 `Pass` | 누가 책임지는가? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p chain-of-responsibility`로 라이브러리 계약을 확인합니다.

## 강의 진행안 (50분)

| 시간 | 활동 |
|---|---|
| 10분 | 1부의 문제를 제시하고 학생이 먼저 해법을 말하기 |
| 10분 | 해결책과 구조, 도입 판단 기준 |
| 15분 | 강의 예제 실행과 질문 |
| 10분 | 2부 오픈소스 한 사례 |
| 5분 | 암기 카드 |

## 설계 명세: 단일 활성 이벤트 관리자

### 학습 목표

- `EventHandler` 계약으로 이벤트 판단 알고리즘을 교체·추가한다.
- `Continue`와 `Activate`를 구분해 책임 연쇄의 조기 종료를 구현한다.
- `EventManager`의 상태를 `Option<Event>`로 모델링해 활성 이벤트가 항상 0개 또는
  1개임을 보장한다.
- 이벤트 교체 시 `deactivated`와 `activated`를 결과로 통보한다.
- 후보가 없을 때 기존 이벤트를 해제하고, 같은 이벤트가 다시 선택되면 중복 전환을
  만들지 않는다.
- 조건문 하나에 계속 정책을 추가하는 방식과 책임 연쇄의 차이를 설명한다.

### 선수 지식

- `struct`, `enum`, `trait`, `impl`, `Option`, `Vec`
- `Box<dyn Trait>`와 동적 디스패치
- `Result`·`match`, 소유권과 `Clone`
- 이전 장: [04. State](../04-state/README.md)

### 설계할 시스템

#### 도메인

이벤트 매니저가 여러 후보를 받아 우선순위, 긴급성, 거리, 쿨다운 같은 정책을
순서대로 적용한다. 정책은 처리기(Handler)로 분리한다.

```text
EventRequest
    │
    ▼
EmergencyHandler ── Activate(alarm) ──┐
    │ Continue                         │ 즉시 종료
    ▼                                  │
PriorityHandler ─── Activate(task) ──┘
    │ Continue
    ▼
EventManager.active: Option<Event>  // 항상 하나 이하
```

#### 핵심 상태 전이

```text
old = normal, new = alarm
        └─ deactivated(normal)
        └─ activated(alarm)
        └─ active = alarm
```

### 기능 요구사항

- [ ] `Event`는 `id`, `priority`, `urgent`를 가진다.
- [ ] `EventRequest`는 한 번에 평가할 후보 목록을 가진다.
- [ ] `EventHandler`는 `Continue` 또는 `Activate(Event)`를 반환한다.
- [ ] `Continue`이면 다음 처리기로 넘어간다.
- [ ] `Activate(Event)`이면 이후 처리기는 실행하지 않는다.
- [ ] `EventManager`는 활성 이벤트를 최대 하나만 보관한다.
- [ ] 새 이벤트가 선택되면 이전 이벤트는 `deactivated`로 보고되고 새 이벤트는
  `activated`로 보고된다.
- [ ] 후보가 없으면 기존 활성 이벤트를 해제하고 `active`를 `None`으로 만든다.
- [ ] 같은 이벤트가 다시 선택되면 `changed == false`이고 중복 전환을 보고하지 않는다.
- [ ] 새 판단 알고리즘은 `EventHandler` 구현과 `push`만으로 추가할 수 있다.

### 사용 사례

#### 긴급 이벤트의 즉시 활성화

긴급 후보가 있으면 `EmergencyHandler`가 즉시 활성화한다. 우선순위 처리기는
실행되지 않는다. 이 규칙은 “특정 조건이면 바로 활성화하고 연쇄를 끝낸다”는
책임 연쇄의 핵심이다.

#### 일반 이벤트의 우선순위 선택

긴급 후보가 없으면 첫 처리기는 `Continue`를 반환하고, `PriorityHandler`가 가장
높은 우선순위 후보 하나를 활성화한다.

#### 활성 이벤트 교체

`normal`이 활성화된 상태에서 `alarm`이 선택되면 결과에는 두 사건이 모두 담긴다.
호출자는 UI 갱신, 사운드 중지·재생, 로그 기록을 이 결과로 처리할 수 있다.

#### 이벤트 소멸

후보가 모두 사라지면 `deactivated`에 이전 이벤트가 담기고 `active`는 `None`이
된다. 매니저 내부에 오래된 이벤트가 남아 있지 않아야 한다.

### 완료 조건

- [ ] 긴급 이벤트가 선택되면 뒤 처리기의 호출 횟수가 0이다.
- [ ] 매니저의 `active_event()`는 항상 `None` 또는 하나의 이벤트만 반환한다.
- [ ] 이벤트 교체 결과에 해제·활성화 이벤트가 모두 기록된다.
- [ ] 후보가 비면 기존 이벤트가 해제된다.
- [ ] 같은 이벤트 재평가 시 `changed`가 `false`다.
- [ ] `cargo test -p chain-of-responsibility --all-targets`가 통과한다.

### 핵심 개념

| 개념 | 이 예제의 역할 |
|---|---|
| `EventHandler` | 정책 하나를 독립된 확장 지점으로 만든다 |
| `Continue` | 현재 정책이 결정하지 못했음을 다음 처리기에 전달한다 |
| `Activate` | 선택을 확정하고 연쇄를 조기 종료한다 |
| `Option<Event>` | 단일 활성 이벤트 불변식을 표현한다 |
| `EventTransition` | 해제·활성화·현재 상태를 외부에 통보한다 |

### 과제

- `CooldownHandler`를 추가해 쿨다운 이벤트를 건너뛴다.
- 긴급 이벤트가 있으면 후속 처리기가 호출되지 않는 테스트를 작성한다.
- 이벤트 교체와 후보 소멸의 전환 결과를 검증한다.
- 판단기를 `Vec<Box<dyn EventHandler>>`에 추가하는 것만으로 확장되는지 확인한다.

### 회고 질문

1. 모든 판단기를 실행해 점수를 합산해야 한다면 책임 연쇄 대신 어떤 패턴이 더 적합한가?
2. `Activate`와 `Continue`를 하나의 `Option<Event>`로 표현하면 무엇을 잃는가?
3. `active: Option<Event>`가 “하나만 활성”이라는 요구사항을 어떻게 드러내는가?
4. 이벤트 교체 시 해제를 먼저 통보해야 하는 이유는 무엇인가?

## 복습 노트: `src/lib.rs`

### 코넬 노트
> **현재 상태(2026-12-28):** `src/lib.rs`가 수정 중입니다. `EventManager`와 `EventTransition`이 주석 처리되어 있고 `EventHandler`는 함수 포인터 타입이라, `cargo test -p chain-of-responsibility`가 컴파일되지 않습니다. 위 본문은 목표 설계(trait 기반)를 설명합니다. 강의 전에 맞춰 주세요.

#### Q. 책임 연쇄의 핵심 동작은?
- 처리기가 결정하면 **즉시 끝내고**, 못 하면 다음으로 넘깁니다.

#### Q. 현재 코드의 모양은?
```rust
type EventHandler = fn(&EventRequest) -> EventDecision;
for handler in &self.handlers {
    match handler(request) {
        EventDecision::Continue => continue,
        answer => return answer,
    }
}
```

#### Q. `fn` 포인터와 `Box<dyn Trait>`의 차이는?
| | `fn` 포인터 | `Box<dyn EventHandler>` |
|---|---|---|
| 상태 보관(쿨다운 시간 등) | 불가 | 가능 |
| 캡처하는 클로저 | 불가 | 가능 |
| 할당 | 없음 | 있음 |

과제의 `CooldownHandler`는 상태가 필요하므로 어느 쪽을 고를지가 좋은 토론거리입니다.

#### Q. `EventDecision`을 `Option<Event>` 대신 쓰는 이유는?
- "다음으로 넘김"이라는 뜻이 이름에 드러나고, 나중에 `Reject` 같은 결정을 추가할 수 있습니다.

### 요약
책임 연쇄는 판단 규칙을 순서 있는 목록으로 만듭니다. 순서가 곧 우선순위입니다. 모두 실행해 합산해야 하면 이 패턴이 아닙니다.

### 파인만식 설명
고객센터에서 1차 상담원이 해결하면 끝, 못 하면 다음 담당자에게 넘깁니다.

### 암기 카드
<details><summary>Q. 모두 <code>Continue</code>이면 <code>handle</code>의 결과는?</summary><code>Continue</code></details>
<details><summary>Q. 처리 순서를 정하는 것은?</summary><code>push</code> 순서</details>
