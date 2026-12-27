# 07. Singleton과 그 대안

> 하나를 만들어 명시적으로 건넵니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
공유 객체가 필요할 때 전역 상태의 부작용 없이 해결합니다.

## 문제
전역 설정은 테넌트가 둘이 되는 순간 깨지고, 테스트끼리 값을 덮어씁니다.

## 해결책
설정을 `Arc`로 만들어 필요한 객체에 넘깁니다. 정말 프로세스에 하나인 값만 `OnceLock`에 둡니다.

## 구조

```mermaid
classDiagram
    RateLimiter --> Config : Arc
    Audit --> Config : Arc
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 전역 대신 전달: 테스트가 서로 다른 설정을 써야 하거나 인스턴스가 둘 이상 될 수 있음

**권장** (리뷰에서 판단)
- 설정·연결처럼 여러 곳이 쓰는 불변 객체는 `Arc`로 전달

**쓰지 않음**
- 대상이 원래 프로세스에 하나(시그널, 전역 로거): `OnceLock`
- 한 곳에서만 쓰는 값

**코드로 강제하기**
- `static mut`를 쓰지 않음(`unsafe_code = "forbid"`)
- 생성자가 `Arc<Config>`를 요구

## 구현 방법
1. 원래 하나인지 묻는다
2. 아니면 `Arc`로 전달한다
3. 맞으면 `OnceLock`을 쓰고 접근 함수를 둔다
4. 가변 전역은 피한다

## 장단점

**장점**
- 테스트마다 다른 설정
- 여러 인스턴스 가능

**단점**
- 전달 코드가 늘어남

## 다른 패턴과의 관계
- DI의 특수한 경우
- 고전 Singleton은 Flyweight 풀처럼 공유를 다루지만 목적이 다르다

참고: [Refactoring.Guru](https://refactoring.guru/ko/design-patterns/singleton)

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tokio 시그널 레지스트리
`tokio-1.54.1/src/signal/registry.rs:144`

```rust
pub(crate) fn globals() -> &'static Globals
where
    OsExtraData: 'static + Send + Sync + Default,
    OsStorage: 'static + Send + Sync + Default,
{
    static GLOBALS: OnceLock<Globals> = OnceLock::new();
    GLOBALS.get_or_init(globals_init)
}
```

**왜 이렇게 만들었나**
- OS 시그널 핸들러는 프로세스에 하나뿐이라 전역이 실제 제약과 맞습니다.
- `OnceLock`으로 처음 쓸 때 한 번만 초기화합니다.
- 반대로 런타임은 여러 개일 수 있어 thread-local context를 씁니다(`runtime/context.rs`).

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/tenant_config.rs`](examples/tenant_config.rs)

```sh
cargo run -p singleton-alternatives --example singleton-alternatives-example
```

| 볼 것 | 던질 질문 |
|---|---|
| 테넌트 두 개가 동시에 동작 | 전역 설정이었다면? |
| `Arc::clone` | 복제되는 것은 무엇인가? |
| `OnceLock` | 이 값은 왜 전역이어도 되나? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p singleton-alternatives`로 라이브러리 계약을 확인합니다.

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
**전역 하나 대신, 하나를 만들어 명시적으로 공유한다.**

### 코넬 노트
#### Q. 전역 singleton의 문제는?
- 의존성이 시그니처에 안 보입니다.
- 테스트마다 다른 설정을 쓰기 어렵고 테스트끼리 간섭합니다.
- 초기화 순서가 숨습니다.

#### Q. 대안은?
```rust
let shared = Arc::new(Config::new(name));
Service::new(shared)
```
- 필요한 곳에 `Arc::clone`해 넘깁니다. 인스턴스는 하나이고 접근 경로는 보입니다.

#### Q. 왜 `Arc`이고 `Mutex`는 없는가?
- `Config`는 만든 뒤 바뀌지 않습니다. 불변 데이터는 lock 없이 공유할 수 있습니다.

#### Q. 전역이 맞는 경우는?
- 자원 자체가 프로세스에 하나일 때(예: OS 시그널 처리). `OnceLock`을 씁니다.

### 요약
질문을 바꿉니다. "하나만 만들고 싶은가?"가 아니라 "원래 하나뿐인가?"입니다. 대부분은 만들어서 넘기면 충분합니다.

### 파인만식 설명
회사 열쇠를 공용 서랍에 두지 않고, 필요한 사람에게 복사 키를 건넵니다. 누가 가졌는지 압니다.

### 암기 카드
<details><summary>Q. 불변 설정 공유에 필요한 최소 도구는?</summary><code>Arc&lt;Config&gt;</code></details>
<details><summary>Q. 러스트에서 지연 초기화 전역은?</summary><code>OnceLock</code> / <code>LazyLock</code></details>
