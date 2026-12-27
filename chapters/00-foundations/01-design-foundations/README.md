# 01. 설계의 기초: 계약·가능한 값·실패

> 바뀌는 것과 바뀌지 않는 것을 나눕니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
패턴을 배우기 전에, 코드의 어느 부분이 바뀌는지 찾아 경계를 긋는 방법을 익힙니다.

## 문제
요금 규칙, 입력 검증, 선택 분기가 한 함수에 섞이면 규칙 하나를 바꿀 때 검증까지 다시 확인해야 합니다.

## 해결책
바뀌는 규칙은 trait, 가능한 값은 enum, 실패는 `Result`로 나눕니다.

## 구조

```mermaid
flowchart LR
    입력 --> 검증[parse: Result]
    검증 --> 규칙[[trait Carrier]]
    규칙 --> 우편
    규칙 --> 특송
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 구현이 2개 이상이고 호출자가 구현을 몰라야 함
- 테스트에서 외부 자원(네트워크·시간·파일)을 바꿔 끼워야 함

**권장** (리뷰에서 판단)
- 같은 `match`나 `if`가 2곳 이상에 반복됨
- `bool` 인자가 동작을 가름

**쓰지 않음**
- 구현이 하나이고 늘 계획이 없음
- 종류가 닫혀 있어 `enum`이면 충분함

**코드로 강제하기**
- trait을 경계로 두고 구체 타입을 비공개로 함
- 실패는 `Result`와 오류 enum으로 노출

## 구현 방법
1. 바뀌는 이유가 다른 코드를 표시한다
2. 값의 종류가 정해져 있으면 enum으로 만든다
3. 실패 종류를 enum으로 만든다
4. 구현이 둘 이상 필요한 곳에만 trait을 둔다

## 장단점

**장점**
- 규칙 추가가 검증 코드를 건드리지 않음
- 실패가 타입에 드러남

**단점**
- 타입이 늘어남
- 이른 추상화는 읽기를 어렵게 함

## 다른 패턴과의 관계
- trait 경계는 Strategy로 이어진다
- enum은 State와 Interpreter의 바탕이다

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. tower의 작은 계약
`tower-service-0.3.3/src/lib.rs:311`

```rust
pub trait Service<Request> {
    type Response;
    type Error;
    type Future: Future<Output = Result<Self::Response, Self::Error>>;
    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>>;
    fn call(&mut self, req: Request) -> Self::Future;
}
```

**왜 이렇게 만들었나**
- 요청을 받아 future를 돌려준다는 것만 약속합니다. 서버·클라이언트·미들웨어가 모두 이 경계를 씁니다.
- 결과와 오류를 연관 타입으로 두어 구현마다 정할 수 있게 합니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/shipping_quote.rs`](examples/shipping_quote.rs)

```sh
cargo run -p design-foundations --example design-foundations-example
```

| 볼 것 | 던질 질문 |
|---|---|
| `enum Region`과 `trait Carrier`의 차이 | 지역은 왜 trait이 아닌가? |
| `parse_grams`가 하나뿐 | 운송사마다 검증이 다르면 어디로 옮기나? |
| `&dyn Carrier` 배열 | 제네릭으로 바꾸면 무엇이 안 되나? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p design-foundations`로 라이브러리 계약을 확인합니다.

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
**바뀌는 것(출력 형식)과 바뀌지 않는 것(입력 검증)을 분리한다.** 모든 패턴의 출발점입니다.

### 코넬 노트
#### Q. `bool hex` 인자는 왜 문제가 되는가?
- `render(input, true)`만 봐서는 `true`의 뜻을 알 수 없습니다.
- 형식이 셋이 되면 `bool`로 표현할 수 없어 분기와 호출부를 모두 고칩니다.

#### Q. trait은 무엇을 약속하는가?
- `FormatAmount::format(&self, amount: u64) -> String`
- "금액을 받아 문자열을 만든다"만 약속합니다. 검증은 `parse`가 맡습니다.

#### Q. 제네릭 `render<F>`와 `render_dyn`은 무엇이 다른가?
| | `render<F: FormatAmount>` | `render_dyn(&dyn FormatAmount)` |
|---|---|---|
| 결정 시점 | 컴파일 타임 | 실행 중 |
| 비용 | 타입마다 코드 생성 | vtable 호출 |
| 쓰는 때 | 타입이 코드에 고정 | 조건에 따라 고름 |

`02` 예제는 `if hex { &Hex } else { &Decimal }`로 **실행 중에** 고르므로 `dyn`을 씁니다.

#### Q. 오류를 왜 `enum`으로 만드는가?
- `AmountError::Empty`와 `InvalidNumber`를 호출자가 `match`로 구분할 수 있습니다.

### 핵심 용어
- **계약(trait)**: 호출자가 의존하는 약속
- **정적 디스패치 / 동적 디스패치**: 호출 대상을 컴파일 때 / 실행 때 정함

### 요약
좋은 설계는 함께 바뀌는 것을 모으고 따로 바뀌는 것을 나눕니다. 러스트에서는 trait이 경계를, `enum`이 가능한 실패를 드러냅니다. 제네릭과 `dyn`은 "언제 결정되는가"로 고릅니다.

### 파인만식 설명
콘센트 규격(trait)이 정해져 있으면 어떤 가전(구현)이든 꽂을 수 있습니다. 벽 속 배선(검증)은 가전이 바뀌어도 그대로입니다.
**자주 헷갈리는 점:** trait을 만들었다고 설계가 좋아지는 것은 아닙니다. 구현이 하나뿐이고 늘 계획이 없으면 함수가 낫습니다.

### 암기 카드
<details><summary>Q. 실행 중 조건으로 구현을 고를 때 쓰는 것은?</summary>trait object <code>&dyn Trait</code> (또는 enum)</details>
<details><summary>Q. <code>bool</code> 인자 대신 쓸 수 있는 것 두 가지는?</summary>enum, trait 구현 타입</details>
<details><summary>Q. <code>parse</code>가 <code>trim</code> 뒤 빈 문자열이면?</summary><code>Err(AmountError::Empty)</code></details>
