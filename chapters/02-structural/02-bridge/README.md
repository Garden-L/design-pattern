# 02. Bridge

> 따로 자라는 두 축을 조합으로 연결합니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
추상(무엇)과 구현(어떻게)을 분리해 독립적으로 확장합니다.

## 문제
알림 종류 2 × 채널 2 = 타입 4개. 3 × 4면 12개가 됩니다.

## 해결책
알림이 `Channel`을 품고 위임합니다. 타입은 종류 + 채널 수만큼만 늘어납니다.

## 구조

```mermaid
classDiagram
    Incident o-- Channel
    Digest o-- Channel
    Channel <|.. Email
    Channel <|.. Sms
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 독립적으로 자라는 축이 2개이고 각 축의 구현이 2개 이상(조합이 곱으로 늘어남)

**권장** (리뷰에서 판단)
- 두 번째 축이 곧 생길 것이 확정됨

**쓰지 않음**
- 축이 하나: trait 하나면 충분
- 두 축이 항상 함께 바뀜

**코드로 강제하기**
- 한 축은 trait, 다른 축은 그 trait을 필드로 갖는 타입

## 구현 방법
1. 독립적인 두 축을 찾는다
2. 한 축을 trait으로 만든다
3. 다른 축이 그것을 필드로 갖는다
4. 조립은 사용하는 쪽에서 한다

## 장단점

**장점**
- 조합 폭발 방지
- 한 축의 변경이 다른 축에 안 퍼짐

**단점**
- 축이 하나면 과설계
- 간접 호출 증가

## 다른 패턴과의 관계
- 코드 모양은 Strategy와 같지만 양쪽이 자라는 구조를 말한다
- Adapter는 사후 맞춤, Bridge는 사전 설계

참고: [Refactoring.Guru](https://refactoring.guru/ko/design-patterns/bridge)

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tokio mpsc의 용량 정책
`tokio-1.54.1/src/sync/mpsc/chan.rs:40`

```rust
pub(crate) trait Semaphore {
    fn is_idle(&self) -> bool;
    fn add_permit(&self);
    fn add_permits(&self, n: usize);
    fn close(&self);
    fn is_closed(&self) -> bool;
}
```

**왜 이렇게 만들었나**
- 송수신 로직(`Chan<T, S>`)은 하나이고, bounded와 unbounded는 `S` 구현만 다릅니다.
- 제네릭이라 unbounded에는 대기 비용이 섞이지 않습니다.
- `pub(crate)`라 사용자는 두 가지 채널 타입만 봅니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/alert_channels.rs`](examples/alert_channels.rs)

```sh
cargo run -p bridge --example bridge-example
```

| 볼 것 | 던질 질문 |
|---|---|
| 문자 채널만 글자를 자름 | 이 규칙은 왜 알림 종류가 아니라 채널에 있나? |
| 타입 4개로 4조합 | 채널을 하나 더하면 코드는 몇 개? |
| `Incident<C>` | 실행 중에 채널을 고르려면? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p bridge`로 라이브러리 계약을 확인합니다.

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
**독립적으로 바뀌는 두 축을 상속 대신 조합으로 연결한다.**

### 코넬 노트
#### Q. 두 축은 무엇인가?
- 메시지 정책: `Notice` (긴급이면 `"! "` 붙이기)
- 표현 방식: `Renderer` (`Plain`, `Brackets`)

#### Q. 어떻게 연결하는가?
```rust
pub struct Notice<R> { renderer: R }
```
- `Notice`가 렌더러를 **소유**하고 마지막에 위임합니다. M×N이 M+N이 됩니다.

#### Q. Strategy와 무엇이 다른가?
- 코드 모양은 거의 같습니다. Bridge는 **양쪽이 자라는 구조**를 말하고, Strategy는 **알고리즘 교체**를 말합니다.

### 요약
Bridge는 조합 수가 곱으로 늘어나는 것을 막습니다. 현재 코드는 긴급도가 `bool`이라 한 축만 확장 가능하게 되어 있습니다.

### 파인만식 설명
리모컨과 TV를 따로 만들면 새 리모컨이 모든 TV에 통합니다.

### 암기 카드
<details><summary>Q. Bridge가 줄이는 타입 수는?</summary>M×N → M+N</details>
<details><summary>Q. 순서: 긴급 표시와 괄호 중 무엇이 바깥인가?</summary>괄호: <code>[! text]</code></details>
