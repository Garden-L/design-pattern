# 00 — Foundations

Rust에서 디자인 패턴을 읽기 위한 공통 기초입니다.

## 패턴 목록

| 개념·오픈소스·노트 | 강의 예제 | 연습 |
|---|---|---|
| [설계의 기초: 계약·가능한 값·실패](01-design-foundations/README.md) | [`shipping_quote.rs`](01-design-foundations/examples/shipping_quote.rs) | [exercise](01-design-foundations/exercise/) |

패턴 디렉터리 구성: `README.md`(개념 → 판단 기준 → 오픈소스 → 노트), `src/`, `examples/`(강의 예제 하나), `tests/`(계약과 비교용 `fixtures/`), `exercise/`.

챕터 루트의 `src/`는 프로젝트에서 재사용하는 API입니다.

## 실행

```sh
cargo test -p foundations
cargo run -p <패키지> --example <패키지>-example
```

## 핵심 용어

borrow, trait, generic, dynamic dispatch, Result, 테스트 계약

<!-- study-notes -->

---

## 챕터 학습 노트

### 마인드맵
```text
설계 기초
├─ 계약: trait
├─ 가능한 값: enum
├─ 실패: Result
└─ 결정 시점: 제네릭(컴파일) / dyn(실행)
```

### 코넬 노트
**Q. 패턴을 배우기 전에 무엇을 먼저 묻는가?** 무엇이 바뀌고 무엇이 그대로인가.

**Q. 패턴을 쓰지 않는 것도 답인가?** 예. 구현이 하나이고 바뀔 계획이 없으면 함수가 낫습니다.

**Q. 러스트가 모양을 바꾸는 제약은?** 상속 없음, 소유권, 가변 인자 없음, `dyn` 제약, future 취소.

### 요약
이후 모든 챕터는 "문제 → 해결 → 판단 기준 → 오픈소스 → 대가 확인" 순서를 반복합니다.

### 전체 학습 지도
| 챕터 | 핵심 질문 |
|---|---|
| [01 생성](../01-creational/README.md) | 누가, 언제 만드는가 |
| [02 구조](../02-structural/README.md) | 어떻게 연결하는가 |
| [03 행동](../03-behavioral/README.md) | 책임과 흐름을 어떻게 나누는가 |
| [04 러스트 고유](../04-rust-native/README.md) | 타입과 소유권으로 무엇을 막는가 |
| [05 동시성](../05-concurrency-async/README.md) | 상태를 누가 소유하는가 |

오픈소스 사례: [교재](../../docs/study/README.md)
