# 08. Template Method

> 뼈대는 고정하고 일부 단계만 바꿉니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
알고리즘의 순서를 한곳에 두고 단계 구현을 위임합니다.

## 문제
CSV와 다른 형식 가져오기가 읽기→검증→저장 순서를 각자 구현하면 검증 누락이 생깁니다.

## 해결책
순서를 아는 `import`는 자유 함수로 두고 단계만 trait으로 받습니다. 밖에서 순서를 덮어쓸 수 없습니다.

## 구조

```mermaid
flowchart LR
    import --> parse --> validate --> save
    parse -.형식별.-> Source
    validate -.형식별.-> Source
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 검증·정리 같은 **공통 단계를 건너뛰면 안 됨**

**권장** (리뷰에서 판단)
- 전처리와 후처리가 구현마다 복사됨

**쓰지 않음**
- 바뀌는 것이 절차 전체: Strategy
- 구현이 하나

**코드로 강제하기**
- 뼈대를 trait 기본 메서드가 아니라 **자유 함수**에 두어 덮어쓰기를 막음

## 구현 방법
1. 공통 순서를 적는다
2. 바뀌는 단계만 trait 메서드로 만든다
3. 순서 함수는 trait 밖에 둔다
4. 기본 동작은 기본 메서드로 준다

## 장단점

**장점**
- 순서 보장
- 중복 제거

**단점**
- 단계 사이 데이터가 늘면 계약이 복잡

## 다른 패턴과의 관계
- Strategy는 알고리즘 전체를 교체
- Factory Method는 생성 단계를 비운 Template Method

참고: [Refactoring.Guru](https://refactoring.guru/ko/design-patterns/template-method)

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. serde Visitor의 기본 메서드
`serde_core-1.0.230/src/de/mod.rs:1543`

```rust
fn visit_borrowed_str<E>(self, v: &'de str) -> Result<Self::Value, E>
where
    E: Error,
{
    self.visit_str(v)
}
```

**왜 이렇게 만들었나**
- 구현자가 `visit_str`만 작성해도 빌린 문자열 입력까지 동작합니다.
- 기본 메서드가 흐름을 정하고 필요한 곳만 덮어씁니다. 더 빠른 처리가 가능한 타입만 덮어씁니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/data_import.rs`](examples/data_import.rs)

```sh
cargo run -p template-method --example template-method-example
```

| 볼 것 | 던질 질문 |
|---|---|
| `import`가 trait 밖 | 기본 메서드였다면 무엇이 가능해지나? |
| 실패 행 | 전체를 취소해야 하나? |
| 연관 타입 | 무엇을 고정하나? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p template-method`로 라이브러리 계약을 확인합니다.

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
**순서는 공통으로 두고 한 단계만 구현체에 맡긴다.**

### 코넬 노트
#### Q. 구조는?
```rust
fn transform(&self, input: &str) -> String;          // 구현체가 채움
fn run(&self, input: &str) -> Result<String, Empty> { // 공통 순서
    let input = input.trim();
    if input.is_empty() { return Err(Empty); }
    Ok(self.transform(input))
}
```

#### Q. 러스트의 한계는?
- 기본 메서드는 **덮어쓸 수 있습니다**. `final`이 없습니다. 강제하려면 `run`을 trait 밖의 제네릭 함수로 옮깁니다.

#### Q. Strategy와의 차이는?
- Template Method: 뼈대 고정 + 구멍. Strategy: 규칙 전체를 객체로 주입.

### 요약
상속 대신 trait 기본 메서드가 뼈대를 담습니다. 전처리·검증이 늘 같을 때 유용합니다.

### 파인만식 설명
편지 양식은 정해져 있고 본문만 각자 씁니다.

### 암기 카드
<details><summary>Q. <code>"  "</code>를 <code>run</code>하면?</summary><code>Err(Empty)</code></details>
<details><summary>Q. 순서를 덮어쓰지 못하게 하려면?</summary>자유 함수 <code>fn run&lt;P: Pipeline&gt;</code></details>
