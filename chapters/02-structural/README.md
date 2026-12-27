# 02 — Structural patterns

객체와 타입의 연결 구조를 Rust의 trait, generic, newtype으로 표현합니다.

## 패턴 목록

| 개념·오픈소스·노트 | 강의 예제 | 연습 |
|---|---|---|
| [Adapter](01-adapter/README.md) | [`payment_gateways.rs`](01-adapter/examples/payment_gateways.rs) | [exercise](01-adapter/exercise/) |
| [Bridge](02-bridge/README.md) | [`alert_channels.rs`](02-bridge/examples/alert_channels.rs) | [exercise](02-bridge/exercise/) |
| [Composite](03-composite/README.md) | [`permission_tree.rs`](03-composite/examples/permission_tree.rs) | [exercise](03-composite/exercise/) |
| [Decorator](04-decorator/README.md) | [`api_middleware.rs`](04-decorator/examples/api_middleware.rs) | [exercise](04-decorator/exercise/) |
| [Facade](05-facade/README.md) | [`order_checkout.rs`](05-facade/examples/order_checkout.rs) | [exercise](05-facade/exercise/) |
| [Flyweight](06-flyweight/README.md) | [`map_markers.rs`](06-flyweight/examples/map_markers.rs) | [exercise](06-flyweight/exercise/) |
| [Proxy](07-proxy/README.md) | [`document_access.rs`](07-proxy/examples/document_access.rs) | [exercise](07-proxy/exercise/) |
| [Newtype](08-newtype/README.md) | [`money_and_ids.rs`](08-newtype/examples/money_and_ids.rs) | [exercise](08-newtype/exercise/) |

패턴 디렉터리 구성: `README.md`(개념 → 판단 기준 → 오픈소스 → 노트), `src/`, `examples/`(강의 예제 하나), `tests/`(계약과 비교용 `fixtures/`), `exercise/`.

챕터 루트의 `src/`는 프로젝트에서 재사용하는 API입니다.

## 실행

```sh
cargo test -p structural
cargo run -p <패키지> --example <패키지>-example
```

## 핵심 용어

adapter, bridge, composite, decorator, facade, flyweight, proxy, newtype

<!-- study-notes -->

---

## 챕터 학습 노트

### 비교표: "감싸는" 패턴 구분
| 패턴 | 바깥 계약 | 목적 |
|---|---|---|
| Adapter | **다른** 계약으로 변환 | 호환 |
| Decorator | 같은 계약 | 기능 추가 |
| Proxy | 같은 계약 | 접근 제어·캐시 |
| Facade | **새로 단순한** 계약 | 복잡함 숨김 |

### 나머지
| 패턴 | 핵심 |
|---|---|
| Bridge | 두 축을 조합 |
| Composite | 하나와 여럿을 같게 |
| Flyweight | 불변 데이터 공유 |
| Newtype | 뜻이 다르면 타입도 다르게 |

### 코넬 노트: 챕터 전체
**Q. 상속 없이 기능을 어떻게 더하는가?** 같은 trait을 구현하는 wrapper.

**Q. 코드 모양이 같은 패턴은 어떻게 구분하는가?** 구조가 아니라 **의도**로 구분합니다.

**Q. 제네릭 wrapper의 대가는?** 타입이 중첩되고 오류 메시지가 길어집니다.

### 요약
구조 패턴은 "무엇이 무엇을 소유하고 어떤 계약으로 보이는가"를 정합니다.

### 복습 질문
1. 캐시를 더하면 Decorator입니까 Proxy입니까?
2. M개 정책과 N개 표현을 타입 M+N개로 만드는 패턴은?

<details><summary>답</summary>1. 원본 호출 여부를 조절하므로 보통 Proxy(경계는 의도에 따름). 2. Bridge.</details>

심화: [오픈소스로 보는 구조 패턴](../../docs/study/02-structural.md)
