# 04 — Rust-native design

전통적인 패턴을 Rust의 enum, typestate, ownership, error type, macro로 다시 표현합니다.

## 패턴 목록

| 개념·오픈소스·노트 | 강의 예제 | 연습 |
|---|---|---|
| [Enum State Machine](01-enum-state-machine/README.md) | [`download_job.rs`](01-enum-state-machine/examples/download_job.rs) | [exercise](01-enum-state-machine/exercise/) |
| [Typestate](02-typestate/README.md) | [`secure_session.rs`](02-typestate/examples/secure_session.rs) | [exercise](02-typestate/exercise/) |
| [RAII](03-raii/README.md) | [`temp_workspace.rs`](03-raii/examples/temp_workspace.rs) | [exercise](03-raii/exercise/) |
| [Interior Mutability](04-interior-mutability/README.md) | [`cached_repository.rs`](04-interior-mutability/examples/cached_repository.rs) | [exercise](04-interior-mutability/exercise/) |
| [오류 설계](05-error-design/README.md) | [`config_loader.rs`](05-error-design/examples/config_loader.rs) | [exercise](05-error-design/exercise/) |
| [Extension Trait](06-extension-trait/README.md) | [`log_masking.rs`](06-extension-trait/examples/log_masking.rs) | [exercise](06-extension-trait/exercise/) |
| [함수 합성](07-function-composition/README.md) | [`request_validation.rs`](07-function-composition/examples/request_validation.rs) | [exercise](07-function-composition/exercise/) |
| [매크로](08-macros/README.md) | [`typed_ids.rs`](08-macros/examples/typed_ids.rs) | [exercise](08-macros/exercise/) |

패턴 디렉터리 구성: `README.md`(개념 → 판단 기준 → 오픈소스 → 노트), `src/`, `examples/`(강의 예제 하나), `tests/`(계약과 비교용 `fixtures/`), `exercise/`.

챕터 루트의 `src/`는 프로젝트에서 재사용하는 API입니다.

## 실행

```sh
cargo test -p rust-native
cargo run -p <패키지> --example <패키지>-example
```

## 핵심 용어

enum state machine, typestate, RAII, RefCell, error source, extension trait, macro hygiene

<!-- study-notes -->

---

## 챕터 학습 노트

### "무엇을 막는가" 표
| 설계 | 막는 실수 | 검출 시점 |
|---|---|---|
| Enum 상태 머신 | 불가능한 상태 | 컴파일(상태), 실행(전이) |
| Typestate | 잘못된 순서 | 컴파일 |
| RAII | 정리 누락 | 자동 실행 |
| 내부 가변성 | (허용 도구) 공유 중 수정 | 실행 |
| 에러 설계 | 원인 유실 | 타입 |
| 확장 trait | 규칙 중복 | - |
| 함수 합성 | 단계 중복 | 컴파일 |
| 매크로 | 반복 코드 | 컴파일 |

### 코넬 노트: 챕터 전체
**Q. 가능한 한 언제 오류를 잡는가?** 컴파일 때. 상태가 실행 중 정해지면 실행 중.

**Q. 러스트 고유 설계가 GoF 패턴을 줄이는 이유는?** 타입 시스템이 규칙을 직접 강제합니다.

### 요약
"문서로 약속"하던 것을 "타입으로 강제"로 옮기는 챕터입니다.

심화: [오픈소스로 보는 러스트 고유 설계](../../docs/study/04-rust-native.md)
