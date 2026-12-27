# 06. Extension Trait

> 남의 타입에 메서드를 더합니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
수정할 수 없는 타입이나 모든 구현자에게 편의 메서드를 제공합니다.

## 문제
로그에 찍기 전 마스킹 함수를 호출부마다 찾아 쓰면 누락됩니다.

## 해결책
trait을 만들고 `str`에 구현해 `email.masked()`처럼 씁니다.

## 구조

```mermaid
classDiagram
    str ..|> Mask
    Mask : +masked()
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 외부 타입에 메서드를 더해야 함(직접 `impl`이 불가능)

**권장** (리뷰에서 판단)
- 같은 변환 코드가 2곳 이상
- 핵심 trait을 작게 유지하고 편의 메서드를 분리

**쓰지 않음**
- 내 타입: 고유 `impl`
- 한 곳에서만 씀: 함수

**코드로 강제하기**
- `~Ext` 이름
- 외부 구현을 막으려면 sealed trait

## 구현 방법
1. `...Ext`처럼 목적이 드러나는 trait을 만든다
2. 대상 타입이나 blanket impl을 작성한다
3. 사용처에서 `use`한다

## 장단점

**장점**
- 읽기 좋은 호출
- 핵심 trait은 작게 유지

**단점**
- import 없이는 안 보임
- 이름 충돌

## 다른 패턴과의 관계
- Decorator는 객체를 감싸고 extension은 메서드만 더한다
- Builder 메서드 제공에 쓰기도 함

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tower의 ServiceExt
`tower-0.5.3/src/util/mod.rs:71`

```rust
pub trait ServiceExt<Request>: tower_service::Service<Request> {
    fn ready(&mut self) -> Ready<'_, Self, Request>
    where
        Self: Sized,
    {
        Ready::new(self)
```

**왜 이렇게 만들었나**
- 핵심 계약 `Service`는 메서드 두 개로 작게 두고 편의 기능은 별도 crate의 확장 trait에 둡니다.
- blanket impl로 모든 `Service`가 자동으로 메서드를 얻습니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/log_masking.rs`](examples/log_masking.rs)

```sh
cargo run -p extension-trait --example extension-trait-example
```

| 볼 것 | 던질 질문 |
|---|---|
| `use`를 지우면 | 어떤 오류인가? |
| 짧은 문자열·한글 | 마스킹이 안전한가? |
| 자유 함수 | 언제 그쪽이 낫나? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p extension-trait`로 라이브러리 계약을 확인합니다.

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
**남의 타입에 우리 메서드를 더한다.**

### 코넬 노트
#### Q. 구조는?
```rust
pub trait SlugExt { fn slug(&self) -> String; }
impl SlugExt for str { .. }
```
- `String`도 `Deref`로 `.slug()`를 쓸 수 있습니다.

#### Q. 사용 조건은?
- `use extension_trait::SlugExt;`가 있어야 보입니다.

#### Q. 왜 `str`에 직접 `impl`하지 못하는가?
- 외부 타입의 고유 메서드는 추가할 수 없습니다. **내 trait**을 통해서만 가능합니다.

#### Q. 규칙의 동작은?
- 공백 기준으로 나눠 `-`로 연결 후 소문자화. 구두점은 남습니다.

### 요약
확장 trait은 orphan rule 안에서 타입을 넓힙니다. 핵심 계약을 작게 유지하는 데도 씁니다.

### 파인만식 설명
기성품에 탈착식 손잡이를 답니다. 손잡이를 가져온(`use`) 곳에서만 보입니다.

### 암기 카드
<details><summary>Q. <code>"  Hello  Rust "</code>의 slug?</summary><code>hello-rust</code></details>
<details><summary>Q. 관례적 이름?</summary><code>~Ext</code></details>
