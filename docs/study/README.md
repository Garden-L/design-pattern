# 오픈소스로 배우는 러스트 디자인 패턴: 학습 가이드

시험일과 배점이 정해지지 않았으므로 날짜별 일정 대신 **수업 순서**를 두었습니다.
우선순위(High/Medium)는 "소스에서 패턴과 이유가 얼마나 분명한가"를 기준으로 한 제 판단입니다.

## 이 교재를 읽는 법

패턴마다 같은 질문에 답합니다.

1. **문제**: 여기서 무엇이 곤란한가
2. **없다면**: 가장 먼저 떠오르는 코드와 그것이 깨지는 지점
3. **해법**: 실제 오픈소스의 모습 (`파일:줄`)
4. **왜**: 이 모양이 된 이유
5. **대가**: 얻는 대신 잃는 것

"왜"에는 강도를 표시합니다. **"어쩔 수 없다"와 "더 낫다"를 구분하는 것이 이 교재의 핵심 훈련입니다.**

| 표시 | 뜻 |
|---|---|
| 🔒 제약 | 언어 규칙이나 문제 조건 때문에 다른 길이 사실상 막힘 |
| ⚖️ 선택 | 대안이 있고, 비용을 비교해 고른 것 |
| 📄 | 원본 소스의 문서·주석에 이유가 적혀 있음 |

📄가 없는 설명은 코드를 읽고 내린 **제 해석**입니다. 원저자의 의도로 단정하지 마세요.
`(added)`가 붙은 예시 코드는 설명용으로 새로 쓴 것이며 컴파일해 확인하지 않았습니다.

## 러스트가 패턴의 모양을 바꾸는 다섯 가지 제약
아래 다섯 개를 먼저 가르치면 나머지 설명이 대부분 여기로 돌아옵니다.

| 제약 | 결과로 나타나는 설계 |
|---|---|
| future는 `.await` 지점에서 언제든 drop될 수 있다 | RAII, `Permit` |
| `poll`은 중간에 반환했다가 다시 불린다 | enum 상태 머신 |
| 상속이 없다 | trait + 감싸기(Decorator), 확장 trait |
| 제네릭 메서드가 있는 trait은 `dyn`으로 쓸 수 없다 | enum 디스패치, Visitor의 정적 조합 |
| 가변 인자 제네릭이 없다 | 매크로로 튜플 구현 생성 |

## 우선순위와 수업 순서
| 회차 | 파일 | High | Medium |
|---|---|---|---|
| 1 | [01-creational.md](01-creational.md) | Builder, Singleton 대안 | Factory, DI, Object Pool, Abstract Factory, Prototype |
| 2 | [02-structural.md](02-structural.md) | Decorator, Adapter, Bridge | Proxy, Newtype, Facade, Composite, Flyweight |
| 3 | [03-behavioral.md](03-behavioral.md) | State, Visitor, 책임 연쇄, Observer | Strategy, Command, Template Method, Iterator, Mediator, Memento, Interpreter |
| 4 | [04-rust-native.md](04-rust-native.md) | RAII, Typestate, 매크로 | Enum 상태 머신, 확장 trait, 내부 가변성, 에러 설계, 함수 합성 |
| 5 | [05-concurrency-async.md](05-concurrency-async.md) | Actor, Work Stealing, Backpressure | Pipeline, Graceful shutdown |

처음이라면 4회차의 RAII를 1회차보다 먼저 읽어도 좋습니다.

## 소스 기준
tokio 1.54.1 · axum 0.8.9 · tower 0.5.3 · serde_core 1.0.230 · tracing-core 0.1.36 · hyper 1.13.0
위치: `~/.cargo/registry/src/index.crates.io-*/<crate>-<version>/src/`
코드 위치의 전체 목록은 [코드 읽기 노트](../notes/2026-12-28-oss-patterns-code-reading.md)를 보세요.

## 강사용 진행 제안
각 High 주제는 **문제 → 학생에게 "없다면" 코드를 짜게 하기 → 깨지는 지점 토론 → 원본 읽기** 순서가 효과적입니다.

## Gaps
- [?] 시험일·형식·수업 시간: 알려주시면 일정표와 문제 형식을 맞춥니다.
- [?] Interpreter: 읽은 crate에 좋은 예가 없습니다.
- [?] Memento: 정석 예가 없습니다.
