# 01. Channel Pipeline

> 단계를 채널로 잇습니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
처리 단계를 분리해 동시에 실행하고 속도 차이를 조절합니다.

## 문제
로그 읽기·파싱·저장을 한 루프에서 하면 가장 느린 단계가 전체를 막고 책임이 섞입니다.

## 해결책
단계마다 스레드를 두고 크기가 제한된 채널로 연결합니다. 송신자가 닫히면 끝이 전파됩니다.

## 구조

```mermaid
flowchart LR
    읽기 -->|sync_channel| 파싱 -->|sync_channel| 집계
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 단계별 처리 속도가 다르고 **동시에** 진행해야 함

**권장** (리뷰에서 판단)
- CPU 작업이 입력 순으로 쌓여 병목

**쓰지 않음**
- 단일 스레드로 성능 목표를 만족
- 순서 복원 비용이 이득보다 큼

**코드로 강제하기**
- 채널은 bounded
- sender drop으로 종료
- 모든 스레드 join

## 구현 방법
1. 단계를 나눈다
2. 유한 버퍼를 쓴다
3. 송신자 drop으로 종료를 알린다
4. 실패 전파 방법을 정한다
5. 모두 join한다

## 장단점

**장점**
- 배압
- 단계별 독립

**단점**
- 지연·복사 비용
- 종료와 오류 처리 설계 필요

## 다른 패턴과의 관계
- 책임 연쇄는 한 곳에서 끝나고 pipeline은 모두 거친다
- Actor는 상태를 가진 단계

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tokio의 bounded channel
`tokio-1.54.1/src/sync/mpsc/bounded.rs:159`

```rust
pub fn channel<T>(buffer: usize) -> (Sender<T>, Receiver<T>) {
    assert!(buffer > 0, "mpsc bounded channel requires buffer > 0");
    let semaphore = Semaphore {
        semaphore: semaphore::Semaphore::new(buffer),
        bound: buffer,
    };
    let (tx, rx) = chan::channel(semaphore);
    let tx = Sender::new(tx);
```

**왜 이렇게 만들었나**
- 버퍼 크기를 semaphore permit으로 관리해 가득 차면 송신자가 기다립니다.
- 0은 허용하지 않고 즉시 panic합니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/log_pipeline.rs`](examples/log_pipeline.rs)

```sh
cargo run -p channel-pipeline --example channel-pipeline-example
```

| 볼 것 | 던질 질문 |
|---|---|
| 버퍼 크기 | 1이면 무엇이 달라지나? |
| 송신자 drop | 안 하면 어떻게 되나? |
| 파싱 실패 | 멈출 것인가 건너뛸 것인가? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p channel-pipeline`로 라이브러리 계약을 확인합니다.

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
**생산 → 병렬 처리 → 수집을 채널로 잇고, 순서는 번호로 복원한다.**

### 코넬 노트
#### Q. 흐름은?
`producer → sync_channel(workers) → worker N개 → channel → 수집 → sequence 정렬`

#### Q. 왜 입력만 bounded인가?
- 생산자가 앞서 달리지 못하게 합니다. 출력은 입력이 유한하므로 총량이 제한됩니다(소스 주석).

#### Q. 종료는 어떻게 알리는가?
- 모든 sender가 drop되면 `recv`가 `Err`입니다. `drop(receiver); drop(results);`가 중요합니다. 빼면 수집이 끝나지 않을 수 있습니다.

#### Q. lock은 언제까지 잡는가?
- `recv` 동안만. `job.process()`는 lock 밖에서 실행합니다.

#### Q. `thread::scope`의 이점은?
- 함수가 끝나기 전에 모든 스레드가 join됩니다.

### 요약
파이프라인 설계의 핵심은 채널 용량, 종료 신호, 순서 복원 세 가지입니다.

### 파인만식 설명
접수 창구에 번호표를 주고 여러 창구가 처리한 뒤 번호순으로 정리합니다.

### 암기 카드
<details><summary>Q. <code>workers == 0</code>?</summary><code>Err(ZeroWorkers)</code></details>
<details><summary>Q. 빈 입력?</summary>sender drop으로 EOF, 빈 결과</details>
