# 04. Async Pipeline과 안전한 종료

> 종료 신호를 받으면 새 입력을 막고 남은 일을 끝냅니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
비동기 단계들을 잇고 취소와 종료를 안전하게 처리합니다.

## 문제
종료 시 task를 그냥 버리면 받은 데이터가 처리되지 않은 채 사라집니다.

## 해결책
`select!`로 종료 신호를 받고, 수신 쪽을 `close`한 뒤 남은 메시지를 비웁니다(drain).

## 구조

```mermaid
sequenceDiagram
    종료신호->>수신기: shutdown
    수신기->>수신기: close()
    loop 남은 메시지
        수신기->>처리: item
    end
    처리-->>호출자: 완료
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- **취소**나 종료 신호를 작업과 함께 기다려야 함

**권장** (리뷰에서 판단)
- 대기가 대부분인 I/O 단계가 이어짐

**쓰지 않음**
- CPU 위주 작업: thread 또는 `spawn_blocking`
- 동기 코드로 충분

**코드로 강제하기**
- 취소 경로를 서명에 드러냄
- blocking 호출 금지

## 구현 방법
1. 종료 신호를 정한다
2. 새 입력을 거절한다
3. 남은 것을 처리한다
4. 제한 시간을 둔다
5. 모든 task를 기다린다

## 장단점

**장점**
- 데이터 유실 감소
- 예측 가능한 배포 종료

**단점**
- 종료가 느려질 수 있음
- 취소 안전성을 따져야 함

## 다른 패턴과의 관계
- Channel pipeline의 비동기판
- Observer식 종료 알림은 watch

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tokio Receiver::close
`tokio-1.54.1/src/sync/mpsc/bounded.rs:478`

```rust
pub fn close(&mut self) {
    self.chan.close();
}
```

**왜 이렇게 만들었나**
- 새 전송만 막고 이미 들어온 메시지는 계속 읽을 수 있습니다. 그래서 drain이 가능합니다.

## 사례 2. axum의 graceful shutdown
`axum-0.8.9/src/serve/mod.rs:151`

```rust
pub fn with_graceful_shutdown<F>(self, signal: F) -> WithGracefulShutdown<L, M, S, F>
where
    F: Future<Output = ()> + Send + 'static,
{
    WithGracefulShutdown {
        listener: self.listener,
        make_service: self.make_service,
        signal,
        _marker: PhantomData,
    }
}
```

**왜 이렇게 만들었나**
- 종료 신호를 future로 받아 어떤 조건이든 쓸 수 있습니다.
- 신호 이후 새 연결을 받지 않고 진행 중인 연결을 마칩니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/ingest_with_shutdown.rs`](examples/ingest_with_shutdown.rs)

```sh
cargo run -p async-pipeline --example async-pipeline-example
```

| 볼 것 | 던질 질문 |
|---|---|
| `close` 뒤의 `send` | 송신자는 무엇을 받나? |
| drain 없이 반환 | 몇 건이 사라지나? |
| `select!`에서 취소되는 future | 잃는 것이 있는가? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p async-pipeline`로 라이브러리 계약을 확인합니다.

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
**`select!`로 작업 수신과 취소를 동시에 기다린다.**

### 코넬 노트
#### Q. `select!` 코드는?
```rust
tokio::select! {
    biased;
    _ = &mut cancel => return Err(Cancelled),
    job = input.recv() => match job { Some(job) => .., None => return Ok(results) }
}
```

#### Q. `biased`의 효과는?
- 위에서부터 검사합니다. 둘 다 준비되면 **취소가 이깁니다**.

#### Q. cancel sender를 drop하면?
- `&mut cancel`이 완료(`Err`)되어 `_` 패턴이 받으므로 취소로 처리됩니다.

#### Q. 취소 시 부분 결과는?
- 버려집니다.

#### Q. 함정은?
- `job.process()`는 executor 스레드에서 실행됩니다. 오래 걸리면 `spawn_blocking`을 검토합니다.

### 요약
async 파이프라인은 task를 만들지 않아도 됩니다. 취소 지점과 우선순위를 명시하는 것이 핵심입니다.

### 파인만식 설명
전화와 초인종을 동시에 기다리되 "화재 경보"가 울리면 먼저 반응합니다.

### 암기 카드
<details><summary>Q. 입력 sender가 모두 drop되면?</summary><code>Ok(results)</code></details>
<details><summary>Q. <code>&mut cancel</code>인 이유?</summary>루프에서 같은 future를 계속 사용</details>
