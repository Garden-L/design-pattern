# 러스트로 배우는 디자인 패턴

디자인 패턴을 러스트의 소유권, 트레잇, enum, 동시성 모델로 배우는 강의·학습 자료입니다.

## 시작하기

```bash
cargo test -p builder
cargo run -p builder --example builder-example
```

## 구성

| 위치 | 내용 |
|---|---|
| [00 설계 기초](chapters/00-foundations/README.md) | 계약, 가능한 값, 실패 |
| [01 생성](chapters/01-creational/README.md) | 누가, 언제 만드는가 |
| [02 구조](chapters/02-structural/README.md) | 어떻게 연결하는가 |
| [03 행동](chapters/03-behavioral/README.md) | 책임과 흐름을 어떻게 나누는가 |
| [04 러스트 고유](chapters/04-rust-native/README.md) | 타입과 소유권으로 무엇을 막는가 |
| [05 동시성·비동기](chapters/05-concurrency-async/README.md) | 상태를 누가 소유하는가 |
| `projects/` | 통합 프로젝트 |
| [오픈소스 교재](docs/study/README.md) | tokio·axum 등으로 읽는 패턴 |
| [강의 안내](docs/course/README.md) · [강사용](docs/instructor/instructor-guide.md) | 운영 자료 |

각 패턴 디렉터리의 `README.md`는 **개념 → 도입 판단 기준 → 오픈소스 구현과 이유 → 예제·실습·복습** 순서입니다. 처음이라면 [Builder](chapters/01-creational/03-builder/README.md)부터 읽으세요.

## 실습

각 패턴의 `exercise/src/lib.rs`에 직접 구현하고 `exercise/tests/`에 테스트를 추가합니다.

## 확인 명령

```bash
cargo fmt --all -- --check
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
```

> **현재 상태(2026-12-28):** 책임 연쇄 `src/lib.rs`가 수정 중이라 이에 의존하는 일부 패키지(chain-of-responsibility, behavioral, event-pipeline, event-arbiter 관련)는 전체 명령이 실패할 수 있습니다.
