# 07. Visitor

> 데이터 구조는 두고 연산을 더합니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
객체 구조에 새 연산을 추가하되 구조는 바꾸지 않습니다.

## 문제
배포 설정 트리에 메모리 합계, 위험 검사, 출력 기능이 계속 붙으면 노드 타입이 모든 기능을 알게 됩니다.

## 해결책
순회는 노드가 하고, 연산은 `Visitor` 구현이 담당합니다.

## 구조

```mermaid
classDiagram
    Node ..> Visitor : accept
    Visitor <|.. TotalMemory
    Visitor <|.. Risks
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 원소 종류는 안정적이고 **외부 사용자가 연산을 추가**해야 함

**권장** (리뷰에서 판단)
- 같은 트리 순회 코드가 연산마다 복사됨

**쓰지 않음**
- 연산이 1~2개: `match`
- 원소 종류가 자주 늘어남

**코드로 강제하기**
- 순회는 `accept` 한 곳에 둠
- 방문 메서드에 기본 구현을 두지 않아 누락을 잡음

## 구현 방법
1. 노드 종류를 정한다
2. 방문 메서드를 계약에 둔다
3. 순회를 한곳에 둔다
4. 연산마다 구현한다

## 장단점

**장점**
- 연산 추가가 쉬움
- 연산의 상태가 한곳에

**단점**
- 노드 종류를 더하면 모든 visitor 수정
- 노드가 닫힌 enum이면 `match`가 더 간단

## 다른 패턴과의 관계
- Composite와 함께 쓴다
- Interpreter의 평가를 visitor로 분리할 수 있다

참고: [Refactoring.Guru](https://refactoring.guru/ko/design-patterns/visitor)

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. serde의 Visitor
`serde_core-1.0.230/src/de/mod.rs:1317`

```rust
pub trait Visitor<'de>: Sized {
    type Value;
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result;
    fn visit_bool<E>(self, v: bool) -> Result<Self::Value, E>
    where
        E: Error,
    {
        Err(Error::invalid_type(Unexpected::Bool(v), &self))
    }
    fn visit_i8<E>(self, v: i8) -> Result<Self::Value, E>
    where
        E: Error,
    {
        self.visit_i64(v as i64)
    }
    fn visit_i16<E>(self, v: i16) -> Result<Self::Value, E>
```

**왜 이렇게 만들었나**
- 포맷(JSON 등)은 무엇이 들어 있는지 알고, 타입은 무엇을 만들지 압니다. 두 쪽을 방문 메서드로 연결합니다.
- 기본 구현이 타입 오류를 돌려주므로 필요한 것만 구현합니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/config_checks.rs`](examples/config_checks.rs)

```sh
cargo run -p visitor --example visitor-example
```

| 볼 것 | 던질 질문 |
|---|---|
| 새 검사 추가 | 노드 코드를 고치는가? |
| 새 노드 추가 | 컴파일 오류는 몇 곳? |
| enum과 `match` | 이 트리에 visitor가 정말 필요한가? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p visitor`로 라이브러리 계약을 확인합니다.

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
**원소 구조는 고정하고 연산을 밖에서 추가한다.**

### 코넬 노트
#### Q. 구조는?
- `enum Element { Text, Number }`, `trait Visitor { visit_text, visit_number }`, `Element::accept`, 구현 `Summary`

#### Q. `accept`가 하는 일은?
- `match` 한 번으로 알맞은 `visit_*`를 부릅니다. 순회 분기가 **한곳**에 있습니다.

#### Q. 확장의 방향은?
- 새 연산: `Visitor` 구현 추가 (쉬움)
- 새 원소: trait에 메서드 추가 → 모든 visitor 수정

### 요약
enum이 있는 러스트에서는 `match`가 기본 해법입니다. Visitor는 연산이 많거나 외부 사용자가 연산을 추가해야 할 때 값어치가 있습니다.

### 파인만식 설명
박물관 전시물은 그대로이고, 안내 해설사(연산)만 바꿔 데려옵니다.

### 암기 카드
<details><summary>Q. <code>&mut impl Visitor</code>가 <code>&mut</code>인 이유?</summary>방문 중 결과를 누적</details>
<details><summary>Q. 원소 추가가 잦다면?</summary>Visitor 대신 trait 메서드 설계 검토</details>
