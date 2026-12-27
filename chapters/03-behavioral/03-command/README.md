# 03. Command

> 요청을 값으로 만듭니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
작업을 객체로 만들어 저장, 전달, 취소할 수 있게 합니다.

## 문제
편집 기능을 메서드 호출로만 처리하면 되돌리기에 필요한 정보가 남지 않습니다.

## 해결책
명령이 `apply`와 `undo`를 갖고, 이력이 undo·redo 스택을 관리합니다.

## 구조

```mermaid
classDiagram
    History o-- Command : done, undone
    Command <|.. Insert
    Command <|.. Delete
    Command ..> Document
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 작업을 **저장·전송·재실행·취소**해야 함(undo, 작업 큐, 감사 로그)

**권장** (리뷰에서 판단)
- 실행 시점과 요청 시점이 다름

**쓰지 않음**
- 바로 호출하고 끝남
- 되돌릴 수 없는 부작용에 undo를 약속하게 됨

**코드로 강제하기**
- 상태 변경은 `Command`를 거쳐서만 하게 필드를 비공개로 함

## 구현 방법
1. 작업을 타입으로 만든다
2. 되돌리는 데 필요한 값을 실행 때 저장한다
3. 이력을 관리한다
4. 새 명령이 오면 redo를 비운다

## 장단점

**장점**
- 취소·재실행·기록·지연 실행

**단점**
- 명령마다 타입
- 역연산이 없는 작업도 있음

## 다른 패턴과의 관계
- Memento는 상태를 저장하고 Command는 작업을 저장한다
- Work queue는 명령을 줄 세운다

참고: [Refactoring.Guru](https://refactoring.guru/ko/design-patterns/command)

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tokio의 blocking 작업
`tokio-1.54.1/src/runtime/blocking/task.rs:6`

```rust
pub(crate) struct BlockingTask<T> {
    func: Option<T>,
}
```

**왜 이렇게 만들었나**
- 클로저를 값으로 감싸 나중에 다른 스레드에서 실행합니다.
- `Option`인 이유는 `FnOnce`를 꺼내 한 번만 실행하기 위해서입니다.
- 취소(undo) 기능이 없는, 실행을 미루는 형태의 Command입니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/editor_history.rs`](examples/editor_history.rs)

```sh
cargo run -p command --example command-example
```

| 볼 것 | 던질 질문 |
|---|---|
| `Delete`가 저장하는 값 | 없으면 undo가 가능한가? |
| 새 명령 뒤 redo | 왜 비우는가? |
| 메일 발송 명령 | `undo`는 무엇이어야 하나? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p command`로 라이브러리 계약을 확인합니다.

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
**작업을 값으로 만들고, 되돌리는 법까지 담는다.**

### 코넬 노트
#### Q. 구조는?
- `trait Command { execute, undo }`, 대상 `Context { balance }`, 구현 `Add { amount, executed }`

#### Q. `executed` 플래그가 막는 것은?
- 두 번 실행(`AlreadyExecuted`), 실행 전 취소(`NotExecuted`)

#### Q. overflow가 나면?
- `checked_add` 결과를 확인한 **뒤에** 상태를 바꿉니다. 실패하면 잔액과 `executed` 모두 그대로입니다.

#### Q. 한계는?
- 다른 `Context`에 `undo`를 걸어도 막지 못합니다. 이력 관리자도 아닙니다(소스 주석).

### 요약
Command는 요청을 저장·전달·취소할 수 있게 만듭니다. 실패 시 상태가 변하지 않게 하는 순서가 중요합니다.

### 파인만식 설명
식당 주문표입니다. 적어 두면 나중에 만들 수도, 취소할 수도 있습니다.

### 암기 카드
<details><summary>Q. 상태 변경 전에 해야 할 일은?</summary>실패 가능한 계산을 끝내기</details>
<details><summary>Q. 이 undo 방식은?</summary>역연산(inverse delta)</details>
