# 05 — Concurrency and async

채널, actor, bounded queue, async pipeline에서 소유권과 종료 규칙을 공부합니다.

## 패턴 목록

| 개념·오픈소스·노트 | 강의 예제 | 연습 |
|---|---|---|
| [Channel Pipeline](01-channel-pipeline/README.md) | [`log_pipeline.rs`](01-channel-pipeline/examples/log_pipeline.rs) | [exercise](01-channel-pipeline/exercise/) |
| [Actor](02-actor/README.md) | [`bank_account.rs`](02-actor/examples/bank_account.rs) | [exercise](02-actor/exercise/) |
| [Work Queue](03-work-queue/README.md) | [`thumbnail_workers.rs`](03-work-queue/examples/thumbnail_workers.rs) | [exercise](03-work-queue/exercise/) |
| [Async Pipeline과 안전한 종료](04-async-pipeline/README.md) | [`ingest_with_shutdown.rs`](04-async-pipeline/examples/ingest_with_shutdown.rs) | [exercise](04-async-pipeline/exercise/) |

패턴 디렉터리 구성: `README.md`(개념 → 판단 기준 → 오픈소스 → 노트), `src/`, `examples/`(강의 예제 하나), `tests/`(계약과 비교용 `fixtures/`), `exercise/`.

공유 Job 타입은 `00-core/`에 있습니다. 챕터 루트의 `src/`는 프로젝트에서 재사용하는 API입니다.

## 실행

```sh
cargo test -p concurrency-async
cargo run -p <패키지> --example <패키지>-example
```

## 핵심 용어

channel, actor, work queue, backpressure, cancellation, join, wake-up

<!-- study-notes -->

---

## 챕터 학습 노트

### 비교표
| 구조 | 상태 소유 | 순서 | 종료 |
|---|---|---|---|
| Channel pipeline | 각 단계 | 번호로 복원 | sender drop |
| Actor | 한 스레드 | 메일박스 순 | `Shutdown` 메시지 + join |
| Work queue | 큐 + worker | 번호로 복원 | close → join |
| Async pipeline | 한 future | 수신 순 | EOF 또는 취소 |

### 설계할 때 반드시 답할 5가지
1. 상태는 누가 소유하는가?
2. 큐가 가득 차면? (대기 / 버림 / 거절)
3. 순서가 중요한가?
4. 어떻게 끝났음을 아는가?
5. 중간에 실패하거나 취소되면?

### 코넬 노트: 챕터 전체
**Q. thread와 async의 선택 기준은?** CPU 작업은 thread, 대기가 많은 I/O는 async.

**Q. 교착의 흔한 원인은?** sender를 drop하지 않음, lock을 쥔 채 대기, 순환하는 bounded 채널.

### 요약
동시성 패턴의 절반은 시작이 아니라 **종료** 설계입니다.

심화: [오픈소스로 보는 동시성](../../docs/study/05-concurrency-async.md)
