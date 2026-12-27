# 02. Typestate

> 잘못된 순서의 호출을 컴파일되지 않게 합니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
객체의 상태를 타입에 담아 가능한 메서드를 제한합니다.

## 문제
로그인 전에 데이터를 요청하는 코드는 런타임 검사로는 실행해야 발견됩니다.

## 해결책
`Session<State>`를 만들고 상태별 `impl`에만 메서드를 둡니다. 전이는 `self`를 소비합니다.

## 구조

```mermaid
stateDiagram-v2
    Disconnected --> Connected : connect
    Connected --> Authenticated : authenticate
    Authenticated --> Authenticated : fetch
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 잘못된 순서의 호출이 **배포 후 발견되면 안 되는** API이고, 순서가 컴파일 때 정해짐

**권장** (리뷰에서 판단)
- 공개 라이브러리의 필수 단계가 2~3개

**쓰지 않음**
- 상태가 실행 중 입력으로 정해짐: enum
- 필수값을 생성자 인자로 받으면 끝남

**코드로 강제하기**
- 다음 메서드를 해당 상태의 `impl`에만 둠
- `compile_fail` doctest로 고정

## 구현 방법
1. 상태마다 타입을 만든다
2. 상태별 impl을 쓴다
3. 전이가 `self`를 받아 새 타입을 돌려준다
4. 실패 시 이전 상태를 돌려줄지 정한다

## 장단점

**장점**
- 순서 오류를 컴파일 타임에 차단
- 실행 비용 없음

**단점**
- 런타임에 정해지는 상태에는 부적합
- 타입이 호출자에게 퍼짐

## 다른 패턴과의 관계
- State는 런타임
- Builder의 필수 필드 강제에도 쓴다

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. axum Router의 상태 타입
`axum-0.8.9/src/routing/mod.rs:408`

```rust
pub fn with_state<S2>(self, state: S) -> Router<S2> {
    map_inner!(self, this => RouterInner {
        path_router: this.path_router.with_state(state.clone()),
        fallback_router: this.fallback_router.with_state(state.clone()),
        default_fallback: this.default_fallback,
        catch_all_fallback: this.catch_all_fallback.with_state(state),
```

**왜 이렇게 만들었나**
- `Router<S>`의 `S`는 "아직 필요한 상태"입니다. `with_state`가 이를 채우면 타입이 바뀝니다.
- 서버에 넘길 수 있는 것은 `Router<()>`라서 상태를 빠뜨리면 컴파일되지 않습니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/secure_session.rs`](examples/secure_session.rs)

```sh
cargo run -p typestate --example typestate-example
```

| 볼 것 | 던질 질문 |
|---|---|
| 주석 처리한 잘못된 호출 | 어떤 오류가 나는가? |
| 소비하는 `self` | 이전 상태를 다시 쓰면? |
| 상태를 `Vec`에 담기 | 왜 어려운가? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p typestate`로 라이브러리 계약을 확인합니다.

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
**진행 상태를 타입으로 만들어, 덜 된 값으로는 `build`가 아예 없게 한다.**

### 코넬 노트
#### Q. 타입은 어떻게 변하는가?
`<MissingMethod, MissingUrl>` → `.method()` → `<Ready, MissingUrl>` → `.url()` → `<Ready, Ready>`
- `build`는 `RequestBuilder<Ready>`(= `<Ready, Ready>`)에만 있습니다.

#### Q. `PhantomData<(M, U)>`의 역할은?
- 실제 값 없이 타입 파라미터를 "사용"합니다. 크기가 0입니다.

#### Q. `method`를 두 번 부를 수 있는가?
- 아니요. `method`는 `MissingMethod` 상태에만 구현됩니다.

#### Q. `build`의 `expect`는 안전한가?
- 타입이 `Ready`면 필드가 `Some`임을 생성 경로가 보장합니다. 컴파일러가 아니라 **설계가** 보장하는 불변식입니다.

### 요약
Typestate는 순서 오류를 컴파일 오류로 바꿉니다. 상태가 실행 중에 결정되면 쓸 수 없습니다.

### 파인만식 설명
서류에 도장 두 개가 다 있어야 제출 창구 문이 **생깁니다**.

### 암기 카드
<details><summary>Q. url 없이 <code>build</code>?</summary>컴파일 오류</details>
<details><summary>Q. 런타임 비용?</summary>타입 상태 자체는 0</details>
