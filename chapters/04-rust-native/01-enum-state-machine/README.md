# 01. Enum State Machine

> 상태를 enum 하나로 만들고 전이를 함수로 씁니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
런타임 상태와 그때만 유효한 데이터를 함께 표현합니다.

## 문제
`status` 문자열과 `Option` 필드 여러 개는 서로 어긋날 수 있습니다.

## 해결책
변형마다 필요한 데이터를 갖고, `(상태, 사건)` `match`가 전이를 정합니다.

## 구조

```mermaid
stateDiagram-v2
    [*] --> Queued
    Queued --> Running : Start
    Running --> Done : 다 받음
    Running --> Failed : Drop
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- `bool`/`Option` 조합으로 **불가능한 상태**를 만들 수 있음

**권장** (리뷰에서 판단)
- 상태별로 다른 데이터가 있음

**쓰지 않음**
- 상태가 진짜 2개뿐인 단순 플래그

**코드로 강제하기**
- variant에 상태 데이터를 넣음
- 와일드카드 `_`를 피함

## 구현 방법
1. 상태와 사건을 enum으로 만든다
2. 소유권을 받아 새 상태를 돌려준다
3. 무시할 조합을 명시한다

## 장단점

**장점**
- 불가능한 상태 제거
- 전이가 한곳

**단점**
- 조합이 많으면 match가 커짐

## 다른 패턴과의 관계
- State 패턴의 러스트식 형태
- Typestate는 컴파일 타임

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tokio task의 Stage
`tokio-1.54.1/src/runtime/task/core.rs:225`

```rust
pub(super) enum Stage<T: Future> {
    Running(T),
    Finished(super::Result<T::Output>),
    Consumed,
}
```

**왜 이렇게 만들었나**
- future 실행 중, 결과 보관, 소비됨을 하나의 값으로 표현합니다. future와 결과가 같은 공간을 씁니다.
- 결과를 꺼내면 `Consumed`가 되어 두 번 읽을 수 없습니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/download_job.rs`](examples/download_job.rs)

```sh
cargo run -p enum-state-machine --example enum-state-machine-example
```

| 볼 것 | 던질 질문 |
|---|---|
| `Running`의 `total` | 다른 상태에서 접근할 수 있나? |
| `on(self, ..)` | 왜 `&mut self`가 아닌가? |
| 마지막 `_` 분기 | 새 상태를 더하면 안전한가? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p enum-state-machine`로 라이브러리 계약을 확인합니다.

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
**`bool` 대신 이름 있는 상태를 쓰고, 전이를 타입에 모은다.**

### 코넬 노트
#### Q. `connected: bool`의 한계는?
- 상태가 셋(`Connecting`)이 되면 `bool`을 하나 더 두고, 불가능한 조합이 생깁니다.

#### Q. 허용 표는?
| | `Connect` | `Send` | `Disconnect` |
|---|---|---|---|
| `Disconnected` | → `Connected` | `NotConnected` | `NotConnected` |
| `Connected` | `AlreadyConnected` | 유지 | → `Disconnected` |

#### Q. `apply`와 개별 메서드는 왜 둘 다 있는가?
- 메서드: 코드에서 직접 호출. `apply`: 실행 중 들어온 `Action`을 처리.

#### Q. 상태에 데이터를 담으려면?
- `Connected { id: u64 }`처럼 variant에 필드를 둡니다. 그 상태에서만 존재합니다.

### 요약
enum 상태 머신은 불가능한 상태를 표현할 수 없게 하는 첫 단계입니다. 잘못된 **전이**는 여전히 실행 중 `Err`입니다.

### 파인만식 설명
문은 열림 아니면 닫힘이지 "둘 다"는 없습니다.

### 암기 카드
<details><summary>Q. 끊긴 상태에서 <code>send</code>?</summary><code>Err(NotConnected)</code></details>
<details><summary>Q. 전이를 컴파일 때 검사하려면?</summary>Typestate</details>
