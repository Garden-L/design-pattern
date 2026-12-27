# 05. Object Pool

> 비싼 자원을 빌려 쓰고 자동으로 반납합니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
개수가 제한되거나 만들기 비싼 객체를 미리 두고 재사용합니다.

## 문제
DB 연결은 서버가 허용하는 개수가 정해져 있습니다. 요청마다 만들면 한도를 넘어 장애가 납니다.

## 해결책
연결을 풀에 두고 `Lease`로 빌려줍니다. 없으면 `Condvar`로 기다리고, `Drop`이 반납합니다.

## 구조

```mermaid
sequenceDiagram
    요청->>Pool: acquire()
    Pool-->>요청: Lease
    Note over Pool: 남은 연결이 없으면 대기
    요청->>Lease: query()
    Lease-->>Pool: drop 시 반납
    Pool-->>Pool: notify_one
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 자원 수에 **외부 상한**이 있음(DB 연결, 라이선스, 장치)
- 상한을 넘으면 장애가 남

**권장** (리뷰에서 판단)
- 측정 결과 생성·할당 비용이 병목

**쓰지 않음**
- 할당이 병목이라는 측정이 없음
- 반납 시 상태를 완전히 초기화할 수 없음

**코드로 강제하기**
- `Drop`으로만 반납
- 원본 자원의 생성자를 풀 모듈 밖에 노출하지 않음

## 구현 방법
1. 풀이 객체의 유일한 생성자가 된다
2. 대여 타입을 만든다
3. `Drop`에서 반납한다
4. 소진 정책(대기·실패·증설)을 정한다
5. 반납 전 상태를 초기화한다

## 장단점

**장점**
- 상한 보장
- 생성 비용 절감

**단점**
- 상태 초기화 누락 위험
- lease를 겹쳐 잡으면 교착

## 다른 패턴과의 관계
- 반납은 RAII
- 접근을 감싼다는 점은 Proxy
- 대기 줄은 backpressure

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tokio blocking pool
`tokio-1.54.1/src/runtime/blocking/pool.rs:77`

```rust
struct Inner {
    inner_impl: InnerImpl,
    thread_name: ThreadNameFn,
    stack_size: Option<usize>,
    after_start: Option<Callback>,
    before_stop: Option<Callback>,
    thread_cap: usize,
    scheduler_threads: usize,
    keep_alive: Duration,
    metrics: SpawnerMetrics,
}
```

**왜 이렇게 만들었나**
- blocking 작업용 스레드는 만들기 비싸므로 재사용하되 `thread_cap`으로 상한을 둡니다.
- `keep_alive` 동안 일이 없으면 줄여 자원을 돌려줍니다.
- 대여·반납 객체가 아니라 작업을 받는 형태라 정석 객체 풀과는 다릅니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/connection_pool.rs`](examples/connection_pool.rs)

```sh
cargo run -p object-pool --example object-pool-example
```

| 볼 것 | 던질 질문 |
|---|---|
| 요청 5개, 연결 2개 | 3번째 요청은 어디서 멈추나? |
| `Lease`의 `Option` | `drop`에서 왜 `take`가 필요한가? |
| `loop`와 `wait` | `if`로 바꾸면 무엇이 문제인가? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p object-pool`로 라이브러리 계약을 확인합니다.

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
**비싼 객체를 빌려 쓰고, 빌림이 끝나면 자동으로 반납한다.**

### 코넬 노트
#### Q. 반납은 누가 하는가?
```rust
impl Drop for Lease<'_> {
    fn drop(&mut self) {
        self.buffer.clear();
        self.pool.free.borrow_mut().push(std::mem::take(&mut self.buffer));
    }
}
```
- 조기 `return`, `?`, panic unwind에서도 반납됩니다.

#### Q. 왜 `clear()` 후 넣는가?
- 이전 사용자의 데이터가 보이지 않게 합니다. **용량(capacity)은 남아** 재할당을 줄입니다.

#### Q. 타입 요소들의 역할은?
| 요소 | 역할 |
|---|---|
| `RefCell` | `&self`로 목록 수정 (단일 스레드) |
| `Lease<'a>` | 풀이 먼저 사라지지 못하게 함 |
| `Deref` | `Vec<u8>`처럼 사용 |
| `Option<Lease>` | 소진 상태를 표현 |

### 요약
풀의 핵심은 재사용보다 **반납 보장**입니다. 러스트에서는 `Drop`과 수명이 이를 맡습니다. 상한이 있으므로 소진 처리 방침이 필요합니다.

### 파인만식 설명
도서관 책입니다. 빌린 사람이 나가면 책이 저절로 서가로 돌아옵니다.
**자주 헷갈리는 점:** 이 풀은 `RefCell`이라 스레드 간 공유가 안 됩니다. 멀티스레드라면 `Mutex`나 채널이 필요합니다.

### 암기 카드
<details><summary>Q. 풀이 비면 <code>acquire</code>는?</summary><code>None</code></details>
<details><summary>Q. 반납을 보장하는 trait은?</summary><code>Drop</code></details>
<details><summary>Q. <code>Lease</code>의 수명 <code>'a</code>가 막는 것은?</summary>대여 중 풀이 drop되는 것</details>
