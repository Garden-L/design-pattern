# 02. Actor

> 상태를 한 곳이 소유하고 메시지로만 접근합니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
공유 가변 상태 없이 동시 요청을 직렬화합니다.

## 문제
계좌 잔액을 여러 스레드가 잠금으로 다루면 확인과 차감 사이에 끼어들기가 생기기 쉽습니다.

## 해결책
잔액은 actor 스레드만 갖고, 요청과 응답 채널을 메시지로 보냅니다.

## 구조

```mermaid
sequenceDiagram
    Handle->>Actor: Withdraw(amount, reply)
    Actor->>Actor: 확인 후 차감
    Actor-->>Handle: reply
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- I/O 자원 하나를 여러 task가 쓰고 lock을 쥔 채 기다려야 함

**권장** (리뷰에서 판단)
- 상태 변경 규칙이 여럿이고 순서가 중요

**쓰지 않음**
- 카운터 하나: atomic
- 짧은 데이터 갱신: `Mutex`

**코드로 강제하기**
- 상태를 worker 안에만 두고 handle만 공개
- 메일박스는 bounded

## 구현 방법
1. 메시지 enum을 만든다
2. 상태를 loop 안에 둔다
3. handle 타입으로 감싼다
4. 응답 채널을 정한다
5. 종료 조건을 정한다

## 장단점

**장점**
- 잠금 없음
- 불변식이 한곳

**단점**
- 처리량이 하나의 task에 묶임
- 순환 요청은 교착

## 다른 패턴과의 관계
- Command 메시지
- Proxy 역할의 handle
- Mutex가 더 간단한 경우도 많음

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tower Buffer의 Worker
`tower-0.5.3/src/buffer/worker.rs:23`

```rust
    pub struct Worker<T, Request>
    where
        T: Service<Request>,
    {
        current_message: Option<Message<Request, T::Future>>,
        rx: mpsc::Receiver<Message<Request, T::Future>>,
        service: T,
        finish: bool,
        failed: Option<ServiceError>,
        handle: Handle,
    }
}
```

**왜 이렇게 만들었나**
- `&mut`가 필요한 service를 task 하나가 소유하고 요청은 채널로 받습니다.
- 여러 호출자는 `Clone` 가능한 `Buffer` handle만 가집니다.
- 실패는 handle에도 공유해 모든 호출자가 같은 원인을 받습니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/bank_account.rs`](examples/bank_account.rs)

```sh
cargo run -p actor --example actor-example
```

| 볼 것 | 던질 질문 |
|---|---|
| 동시 출금 | 잔액이 음수가 될 수 있나? |
| handle drop | actor는 끝나는가? |
| 유한 mailbox | 가득 차면? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p actor`로 라이브러리 계약을 확인합니다.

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
**상태는 한 스레드만 소유하고, 나머지는 메시지를 보낸다.**

### 코넬 노트
#### Q. 메시지는?
- `Add(amount, reply)`, `Value(reply)`, `Shutdown`

#### Q. 응답은 어떻게 받는가?
- 요청마다 reply 채널을 만들어 메시지에 담습니다.

#### Q. overflow 시 상태는?
- 값은 유지되고 호출자만 `Err(Overflow)`를 받습니다.

#### Q. 종료는?
- `shutdown()` 또는 `Drop`이 `Shutdown`을 보내고 `join`합니다. 이후 handle 호출은 `Err(Closed)`.

#### Q. 왜 `Shutdown` 메시지가 필요한가?
- handle 복제본이 sender를 쥐고 있어 drop만으로는 채널이 닫히지 않습니다.

### 요약
Actor는 lock 대신 소유권과 메시지 순서로 안전성을 얻습니다. 메일박스 용량(16)이 backpressure입니다.

### 파인만식 설명
금고지기 한 명에게 쪽지를 보내고 답장을 받습니다.

### 암기 카드
<details><summary>Q. 동시에 <code>add</code>해도 경쟁이 없는 이유?</summary>한 스레드가 순서대로 처리</details>
<details><summary>Q. actor가 자기 자신에게 동기 호출하면?</summary>교착</details>
