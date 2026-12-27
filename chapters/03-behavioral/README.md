# 03 — Behavioral patterns

행동의 교체, 전달, 상태 전환, 순회와 협력을 공부합니다.

## 패턴 목록

| 개념·오픈소스·노트 | 강의 예제 | 연습 |
|---|---|---|
| [Strategy](01-strategy/README.md) | [`shipping_policy.rs`](01-strategy/examples/shipping_policy.rs) | [exercise](01-strategy/exercise/) |
| [Observer](02-observer/README.md) | [`order_events.rs`](02-observer/examples/order_events.rs) | [exercise](02-observer/exercise/) |
| [Command](03-command/README.md) | [`editor_history.rs`](03-command/examples/editor_history.rs) | [exercise](03-command/exercise/) |
| [State](04-state/README.md) | [`order_lifecycle.rs`](04-state/examples/order_lifecycle.rs) | [exercise](04-state/exercise/) |
| [책임 연쇄 (Chain of Responsibility)](05-chain-of-responsibility/README.md) | [`expense_approval.rs`](05-chain-of-responsibility/examples/expense_approval.rs) | [exercise](05-chain-of-responsibility/exercise/) |
| [Iterator](06-iterator/README.md) | [`paged_api.rs`](06-iterator/examples/paged_api.rs) | [exercise](06-iterator/exercise/) |
| [Visitor](07-visitor/README.md) | [`config_checks.rs`](07-visitor/examples/config_checks.rs) | [exercise](07-visitor/exercise/) |
| [Template Method](08-template-method/README.md) | [`data_import.rs`](08-template-method/examples/data_import.rs) | [exercise](08-template-method/exercise/) |
| [Mediator](09-mediator/README.md) | [`form_dialog.rs`](09-mediator/examples/form_dialog.rs) | [exercise](09-mediator/exercise/) |
| [Memento](10-memento/README.md) | [`safe_migration.rs`](10-memento/examples/safe_migration.rs) | [exercise](10-memento/exercise/) |
| [Interpreter](11-interpreter/README.md) | [`discount_rules.rs`](11-interpreter/examples/discount_rules.rs) | [exercise](11-interpreter/exercise/) |

패턴 디렉터리 구성: `README.md`(개념 → 판단 기준 → 오픈소스 → 노트), `src/`, `examples/`(강의 예제 하나), `tests/`(계약과 비교용 `fixtures/`), `exercise/`.

챕터 루트의 `src/`는 프로젝트에서 재사용하는 API입니다.

## 실행

```sh
cargo test -p behavioral
cargo run -p <패키지> --example <패키지>-example
```

## 핵심 용어

strategy, observer, command, state, chain, pipeline, reconciliation, listener

여러 패턴의 조합은 [이벤트 중재기 프로젝트](../../projects/05-event-arbiter/README.md)에서 다룹니다.

<!-- study-notes -->

---

## 챕터 학습 노트

### 비교표
| 패턴 | 한 줄 | 러스트 모양 |
|---|---|---|
| Strategy | 규칙 교체 | trait / 클로저 |
| Observer | 다수에게 알림 | 콜백 목록 / 채널 |
| Command | 작업을 값으로 | trait / enum |
| State | 상태별 전이 | enum |
| 책임 연쇄 | 결정할 때까지 넘김 | 처리기 `Vec` |
| Iterator | 하나씩 꺼냄 | `Iterator` |
| Visitor | 연산 추가 | trait + `match` |
| Template Method | 뼈대 + 구멍 | 기본 메서드 |
| Mediator | 중앙 조정 | 소유 구조체 |
| Memento | 저장·복원 | 비공개 스냅샷 |
| Interpreter | 작은 언어 | enum AST |

### 헷갈리는 쌍
| 쌍 | 구분 |
|---|---|
| Strategy / State | 호출자가 고름 / 객체가 바뀜 |
| Command / Memento | 역연산 / 상태 저장 |
| Observer / Mediator | 알림 / 조정 규칙 |
| Strategy / Template Method | 전체 교체 / 일부 교체 |

### 코넬 노트: 챕터 전체
**Q. 행동 패턴의 공통 질문은?** 흐름과 책임을 누가 가지는가.

**Q. 러스트에서 `enum`이 대신하는 것은?** 닫힌 State, Command, AST.

### 요약
열린 확장은 trait, 닫힌 집합은 enum. 이 한 문장이 챕터 절반의 선택을 결정합니다.

심화: [오픈소스로 보는 행동 패턴](../../docs/study/03-behavioral.md)
