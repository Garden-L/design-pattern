# 02. Abstract Factory

> 함께 써야 하는 것들을 한 팩토리에서 만듭니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
관련 있는 객체 묶음을 구체 타입 없이 생성합니다.

## 문제
저장소는 AWS, 큐는 메모리처럼 섞이면 URI를 서로 이해하지 못합니다. 생성을 따로 하면 이 실수를 막을 수 없습니다.

## 해결책
`Cloud` 하나가 저장소와 큐를 모두 만들고, 연관 타입으로 짝을 고정합니다.

## 구조

```mermaid
classDiagram
    class Cloud {
        <<trait>>
        +storage() Storage
        +queue() Queue
    }
    Cloud <|.. Aws
    Cloud <|.. InMemory
    Aws ..> S3
    Aws ..> Sqs
    InMemory ..> MemoryStorage
    InMemory ..> MemoryQueue
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 섞이면 **오동작**하는 제품이 2종 이상이고, 제품군도 2개 이상

**권장** (리뷰에서 판단)
- 테마·플랫폼·백엔드별 분기가 여러 곳에 흩어짐

**쓰지 않음**
- 제품이 한 종류: Factory Method
- 조합이 섞여도 문제없음
- 제품 종류가 자주 늘어남

**코드로 강제하기**
- 제품 생성자를 비공개로 해 팩토리로만 만들게 함
- 연관 타입으로 짝을 고정

## 구현 방법
1. 제품 종류별 계약을 정한다
2. 제품군 팩토리 계약에 생성 메서드를 모은다
3. 제품군마다 구현한다
4. 업무 코드는 팩토리만 받는다

## 장단점

**장점**
- 조합 실수가 불가능
- 테스트용 제품군으로 통째 교체

**단점**
- 제품 종류를 더하면 모든 팩토리 수정

## 다른 패턴과의 관계
- 메서드 하나하나는 Factory Method와 같다
- 조립 과정이 있으면 Builder
- 팩토리 자체는 DI로 주입한다

참고: [Refactoring.Guru](https://refactoring.guru/ko/design-patterns/abstract-factory)

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. serde의 Serializer
`serde_core-1.0.230/src/ser/mod.rs:373`

```rust
type SerializeSeq: SerializeSeq<Ok = Self::Ok, Error = Self::Error>;
type SerializeTuple: SerializeTuple<Ok = Self::Ok, Error = Self::Error>;
type SerializeTupleStruct: SerializeTupleStruct<Ok = Self::Ok, Error = Self::Error>;
type SerializeTupleVariant: SerializeTupleVariant<Ok = Self::Ok, Error = Self::Error>;
type SerializeMap: SerializeMap<Ok = Self::Ok, Error = Self::Error>;
type SerializeStruct: SerializeStruct<Ok = Self::Ok, Error = Self::Error>;
type SerializeStructVariant: SerializeStructVariant<Ok = Self::Ok, Error = Self::Error>;
fn serialize_bool(self, v: bool) -> Result<Self::Ok, Self::Error>;
fn serialize_i8(self, v: i8) -> Result<Self::Ok, Self::Error>;
```

**왜 이렇게 만들었나**
- 배열·객체·구조체를 쓰는 객체는 같은 포맷의 것이어야 합니다. 연관 타입이 이 짝을 컴파일 타임에 묶습니다.
- 런타임 객체가 아니라 **타입의 묶음**을 고르는 형태라 비용이 없습니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/cloud_provider.rs`](examples/cloud_provider.rs)

```sh
cargo run -p abstract-factory --example abstract-factory-example
```

| 볼 것 | 던질 질문 |
|---|---|
| `upload<C: Cloud>` | 공급자 이름이 업무 코드에 있는가? |
| 연관 타입 | `Box<dyn Storage>`였다면 섞을 수 있는가? |
| `InMemory` | 무엇을 검증하고 무엇은 못 하는가? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p abstract-factory`로 라이브러리 계약을 확인합니다.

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
**서로 어울려야 하는 제품 묶음을 한 팩토리에서 만든다.**

### 코넬 노트
#### Q. 팩토리 메서드와의 차이는?
- 팩토리 메서드: 제품 **하나**
- 추상 팩토리: `button()`과 `checkbox()`를 가진 `UiFactory`가 **제품군** 전체

#### Q. 일관성은 어떻게 보장되는가?
- `Light`를 고르면 두 메서드 모두 `"light"`를 만듭니다. 조합 선택이 한 번뿐입니다.

#### Q. 어느 방향의 확장이 쉽고 어느 쪽이 어려운가?
- 쉬움: 새 테마(`HighContrast`) 추가
- 어려움: 새 위젯(`slider`) 추가 → trait과 **모든** 팩토리 수정

### 핵심 용어
- **제품군(Family)**: 함께 쓰여야 하는 제품들

### 요약
추상 팩토리는 조합 실수를 구조로 막습니다. 테마가 늘 때 유리하고 제품 종류가 늘 때 불리합니다. 어느 축이 더 자주 바뀌는지가 선택 기준입니다.

### 파인만식 설명
가구를 "북유럽 세트"로 사면 의자와 책상이 어긋날 일이 없습니다. 대신 세트에 새 품목을 넣으려면 모든 세트를 바꿔야 합니다.

### 암기 카드
<details><summary>Q. 추상 팩토리가 지키는 불변식은?</summary>같은 제품군끼리만 조합됨</details>
<details><summary>Q. 새 위젯 추가 비용은?</summary>trait과 모든 구현 수정</details>
