# 03. Work Queue

> 정해진 수의 worker가 작업을 나눠 처리합니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
동시 실행 수를 제한합니다.

## 문제
썸네일 요청마다 스레드를 만들면 급증 때 메모리와 CPU가 고갈됩니다.

## 해결책
큐에 작업을 넣고 고정된 worker가 꺼내 처리합니다.

## 구조

```mermaid
flowchart LR
    생산자 --> 큐[유한 큐]
    큐 --> W1[worker 1]
    큐 --> W2[worker 2]
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 작업이 계속 들어오는데 **동시 실행 수를 제한**해야 함

**권장** (리뷰에서 판단)
- task마다 스레드를 만들어 비용이 큼

**쓰지 않음**
- 작업이 적고 한 번뿐: `thread::scope`
- async I/O 대기: task와 semaphore

**코드로 강제하기**
- bounded 큐
- `submit`만 공개
- `Drop`에서 close와 join

## 구현 방법
1. worker 수를 정한다
2. 큐 크기와 가득 찼을 때 정책을 정한다
3. 결과 수집 방법을 정한다
4. 종료 시 큐를 비우고 join한다

## 장단점

**장점**
- 자원 상한
- 급증 흡수

**단점**
- 완료 순서가 섞임
- 큐 대기 지연

## 다른 패턴과의 관계
- Object Pool은 자원을 빌려주고 Work queue는 작업을 나눈다
- Command가 작업 단위

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tokio blocking pool의 작업 투입
`tokio-1.54.1/src/runtime/blocking/pool.rs:462`

```rust
fn spawn_task(&self, task: Task, rt: &Handle) -> Result<(), SpawnError> {
    self.inner
        .inner_impl
        .spawn_task(task, &self.inner.metrics, |thread_mgmt_state| {
            if self.inner.metrics.num_threads() == self.inner.thread_cap {
                return Ok(());
            }
            assert!(thread_mgmt_state.shutdown_tx.is_some());
            let shutdown_tx = thread_mgmt_state.shutdown_tx.clone();
            if let Some(shutdown_tx) = shutdown_tx {
                let id = thread_mgmt_state.worker_thread_index;
                match self.spawn_thread(shutdown_tx, rt, id) {
                    Ok(handle) => {
                        self.inner.metrics.inc_num_threads();
                        thread_mgmt_state.worker_thread_index += 1;
                        thread_mgmt_state.worker_threads.insert(id, handle);
                    }
                    Err(ref e)
                        if is_temporary_os_thread_error(e)
                            && self.num_blocking_threads() > 0 =>
                    {
                    }
```

**왜 이렇게 만들었나**
- 작업을 큐에 넣고, 쉬는 스레드가 있으면 깨우며 상한 안에서만 새로 만듭니다.
- 상한에 닿으면 큐에서 기다립니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/thumbnail_workers.rs`](examples/thumbnail_workers.rs)

```sh
cargo run -p work-queue --example work-queue-example
```

| 볼 것 | 던질 질문 |
|---|---|
| 결과 순서 | 입력 순서가 필요하면? |
| `Mutex<Receiver>` | 작업 중에도 잠겨 있는가? |
| worker panic | 남은 작업은? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p work-queue`로 라이브러리 계약을 확인합니다.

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
**고정된 worker가 큐에서 일을 가져가고, 소유자가 종료를 책임진다.**

### 코넬 노트
#### Q. API는?
- `new(workers)`, `submit(job)`, `close()`, `shutdown() -> Vec<JobResult>`

#### Q. 순서는 어떻게 보장하는가?
- `AtomicUsize`로 번호를 붙이고 종료 때 정렬합니다.

#### Q. `sender: Option<..>`인 이유는?
- `take()`로 sender를 drop해 **큐를 닫기** 위해서입니다.

#### Q. 결과 채널이 없는 이유는?
- 소유자가 join하는 동안 worker가 결과 전송에 막히는 교착을 피합니다(소스 주석). 대신 결과가 메모리에 쌓입니다.

#### Q. `Drop`에서도 join하는 이유는?
- `shutdown`을 잊어도 스레드가 떠돌지 않습니다.

### 요약
작업 큐는 "닫기 → 비우기 → join" 순서가 핵심입니다. bounded 큐라 가득 차면 `submit`이 기다립니다.

### 파인만식 설명
주방의 주문 걸이입니다. 마감하면 새 주문을 안 받고 남은 것을 끝낸 뒤 퇴근합니다.

### 암기 카드
<details><summary>Q. <code>close</code> 후 <code>submit</code>?</summary><code>Err(Closed)</code></details>
<details><summary>Q. 큐 용량?</summary>worker 수</details>
