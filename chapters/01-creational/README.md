# 01 — Creational patterns

생성 시점의 선택, 검증, 복제, 의존성 주입을 공부합니다.

## 패턴 목록

| 개념·오픈소스·노트 | 강의 예제 | 연습 |
|---|---|---|
| [Factory Method](01-factory-method/README.md) | [`export_job.rs`](01-factory-method/examples/export_job.rs) | [exercise](01-factory-method/exercise/) |
| [Abstract Factory](02-abstract-factory/README.md) | [`cloud_provider.rs`](02-abstract-factory/examples/cloud_provider.rs) | [exercise](02-abstract-factory/exercise/) |
| [Builder](03-builder/README.md) | [`db_pool_config.rs`](03-builder/examples/db_pool_config.rs) | [exercise](03-builder/exercise/) |
| [Prototype](04-prototype/README.md) | [`game_monster.rs`](04-prototype/examples/game_monster.rs) | [exercise](04-prototype/exercise/) |
| [Object Pool](05-object-pool/README.md) | [`connection_pool.rs`](05-object-pool/examples/connection_pool.rs) | [exercise](05-object-pool/exercise/) |
| [Dependency Injection](06-dependency-injection/README.md) | [`signup_service.rs`](06-dependency-injection/examples/signup_service.rs) | [exercise](06-dependency-injection/exercise/) |
| [Singleton과 그 대안](07-singleton-alternatives/README.md) | [`tenant_config.rs`](07-singleton-alternatives/examples/tenant_config.rs) | [exercise](07-singleton-alternatives/exercise/) |

패턴 디렉터리 구성: `README.md`(개념 → 판단 기준 → 오픈소스 → 노트), `src/`, `examples/`(강의 예제 하나), `tests/`(계약과 비교용 `fixtures/`), `exercise/`.

챕터 루트의 `src/`는 프로젝트에서 재사용하는 API입니다.

## 실행

```sh
cargo test -p creational
cargo run -p <패키지> --example <패키지>-example
```

## 핵심 용어

factory, builder, prototype, dependency injection, object pool, ownership

<!-- study-notes -->

---

## 챕터 학습 노트

### 비교표 (charting)
| 패턴 | 해결하는 문제 | 러스트 도구 | 대가 | 쓰지 말 것 |
|---|---|---|---|---|
| Factory Method | 만들 타입 교체 | trait + `Box<dyn>` | 할당, 타입 증가 | 종류가 고정 |
| Abstract Factory | 제품군 일관성 | 팩토리 trait | 제품 추가가 어려움 | 조합 제약 없음 |
| Builder | 긴 설정과 검증 | `self` 체이닝 | 누락을 실행 중 발견 | 필수 2~3개 |
| Prototype | 타입 모른 채 복제 | `clone_box` | 복사 비용 | 구체 타입을 앎 |
| Object Pool | 재사용과 반납 | `Drop` + 수명 | 소진 처리 | 생성이 쌈 |
| DI | 의존성 교체 | 생성자 + 제네릭 | 타입 전파 | 순수 계산 |
| Singleton 대안 | 하나를 공유 | `Arc` | 전달 코드 | 원래 하나인 자원 |

### 선택 흐름 (outline)
1. 만들 **종류**가 바뀌는가? → 팩토리. 여러 개가 함께 바뀌면 추상 팩토리
2. 만들 **과정**이 복잡한가? → Builder
3. **기존 것**을 복제하는가? → Prototype
4. **수명·재사용**이 문제인가? → Object Pool
5. **누가 건네주는가**가 문제인가? → DI / Singleton 대안

### 코넬 노트: 챕터 전체
**Q. 생성 패턴의 공통 목적은?** 호출자를 구체 생성 방식에서 떼어 냅니다.

**Q. 러스트에서 패턴이 작아지는 이유는?** `Clone`, `Default`, `enum`, 소유권이 이미 일부를 해결합니다.

**Q. 검증은 어디에 두는가?** 값을 만드는 유일한 통로에 둡니다.

### 요약
생성 패턴은 "무엇을, 언제, 누가 만드는가"를 분리합니다. 먼저 생성자 함수로 충분한지 확인합니다.

### 복습 질문
1. Builder와 Typestate 중 무엇이 누락을 더 일찍 잡습니까?
2. `Arc` 공유와 전역 변수의 차이는 무엇입니까?
3. 추상 팩토리에서 확장이 어려운 방향은?

<details><summary>답</summary>1. Typestate(컴파일 때). 2. 의존성이 시그니처에 보이고 테스트마다 다른 값을 넣을 수 있음. 3. 새 제품 종류 추가.</details>

심화: [오픈소스로 보는 생성 패턴](../../docs/study/01-creational.md)
