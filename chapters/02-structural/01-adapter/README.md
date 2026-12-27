# 01. Adapter

> 바꿀 수 없는 것의 모양을 우리 계약에 맞춥니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
호환되지 않는 인터페이스를 감싸 함께 쓸 수 있게 합니다.

## 문제
결제사마다 금액 타입과 오류 체계가 다릅니다. 주문 로직이 이를 알면 결제사가 늘 때마다 분기가 늘어납니다.

## 해결책
`PaymentGateway` 계약을 정하고 결제사별 어댑터에서 값과 오류를 번역합니다.

## 구조

```mermaid
classDiagram
    checkout ..> PaymentGateway
    PaymentGateway <|.. Alpha
    PaymentGateway <|.. Beta
    Alpha --> alpha_sdk
    Beta --> beta_sdk
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 수정할 수 없는 외부 API의 타입·오류가 도메인 코드에 들어오려 함

**권장** (리뷰에서 판단)
- 외부 API 교체 가능성이 있음
- 단위·부호·오류 체계가 다름

**쓰지 않음**
- 내가 고칠 수 있는 코드: 직접 수정
- 호출이 한 곳이고 변환이 한 줄

**코드로 강제하기**
- 외부 crate 타입을 어댑터 모듈 밖으로 내보내지 않음

## 구현 방법
1. 도메인이 원하는 계약을 먼저 정한다
2. 외부 타입마다 어댑터를 만든다
3. 값 변환의 실패를 처리한다
4. 모르는 오류는 보존한다

## 장단점

**장점**
- 외부 변경이 어댑터에 갇힘
- 가짜 구현으로 테스트

**단점**
- 변환 코드 유지
- 원본의 고유 기능이 가려짐

## 다른 패턴과의 관계
- Facade는 단순화, Adapter는 호환
- Decorator는 같은 계약 유지

참고: [Refactoring.Guru](https://refactoring.guru/ko/design-patterns/adapter)

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. Arc를 표준 Waker로
`tokio-1.54.1/src/util/wake.rs:33`

```rust
pub(crate) fn waker_ref<W: Wake>(wake: &Arc<W>) -> WakerRef<'_> {
    let ptr = Arc::as_ptr(wake).cast::<()>();
    let waker = unsafe { Waker::from_raw(RawWaker::new(ptr, waker_vtable::<W>())) };
    WakerRef {
        waker: ManuallyDrop::new(waker),
        _p: PhantomData,
    }
}
```

**왜 이렇게 만들었나**
- 표준 라이브러리의 `Waker`는 vtable 형식만 받습니다. 내부의 `Wake` 구현을 그 모양으로 바꿉니다.
- `ManuallyDrop`으로 참조 수를 늘리지 않고 빌려 씁니다.
- axum의 `TowerToHyperService`(`serve/mod.rs`)도 tower와 hyper의 서로 다른 계약을 잇는 어댑터입니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/payment_gateways.rs`](examples/payment_gateways.rs)

```sh
cargo run -p adapter --example adapter-example
```

| 볼 것 | 던질 질문 |
|---|---|
| `Unknown(String)` | 모르는 코드를 버리면 무엇이 생기나? |
| `i64::try_from` | `as`였다면? |
| `checkout` | 세 번째 결제사를 붙일 때 바뀌는가? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p adapter`로 라이브러리 계약을 확인합니다.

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
**바꿀 수 없는 API를 우리 계약 모양으로 번역한다.**

### 코넬 노트
#### Q. 두 API는 어디가 다른가?
| | 우리 `PaymentProcessor` | `LegacyGateway` |
|---|---|---|
| 금액 | `u64` | `i64` (cents) |
| 오류 | `PaymentError` 3종 | `GatewayError` 2종 |

#### Q. 어댑터가 하는 일 세 가지는?
1. 값 검사: `amount == 0` → `InvalidAmount`
2. 타입 변환: `i64::try_from` (넘치면 `InvalidAmount`, `as`는 조용히 잘림)
3. 오류 번역: `Rejected → Declined`, `Offline → Unavailable`

#### Q. `LegacyAdapter<G>`는 제네릭인데 왜 구현은 한 타입뿐인가?
- `impl PaymentProcessor for LegacyAdapter<LegacyGateway>`만 있습니다. 게이트웨이마다 메서드와 오류가 달라 각각 `impl`이 필요합니다. **토론:** 여기서 `G`는 필요한가?

### 요약
Adapter는 외부의 용어를 경계에서 끊습니다. 변환 실패를 명시적으로 다루는 것이 핵심입니다.

### 파인만식 설명
여행용 플러그 어댑터입니다. 전기는 같고 모양만 바꿉니다.
**자주 헷갈리는 점:** 기능을 더하면 Decorator, 모양을 바꾸면 Adapter입니다.

### 암기 카드
<details><summary>Q. <code>as i64</code> 대신 <code>try_from</code>을 쓰는 이유?</summary>범위 초과를 오류로 알리기 위해</details>
<details><summary>Q. 금액 0은 게이트웨이까지 가는가?</summary>아니요. 어댑터가 먼저 거절</details>
