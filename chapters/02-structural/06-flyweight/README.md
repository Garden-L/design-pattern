# 06. Flyweight

> 똑같은 불변 데이터는 하나만 둡니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
많은 객체가 공유 가능한 부분을 나눠 메모리를 줄입니다.

## 문제
마커 10만 개가 각자 64KB 아이콘을 가지면 6GB가 넘습니다.

## 해결책
아이콘(공유 상태)은 캐시에 하나씩 두고, 마커는 좌표(고유 상태)와 `Rc`만 가집니다.

## 구조

```mermaid
classDiagram
    IconCache o-- Icon : 종류당 하나
    Marker --> Icon : Rc
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 같은 불변 데이터가 대량으로 중복되어 메모리 한도를 넘음

**권장** (리뷰에서 판단)
- 측정상 중복 할당이 병목

**쓰지 않음**
- 측정이 없음
- 객체 수가 적음
- 공유 대상이 바뀌어야 함

**코드로 강제하기**
- 풀을 통해서만 생성(필드·생성자 비공개)
- `Rc`/`Arc`로 공유

## 구현 방법
1. 공유 상태와 고유 상태를 나눈다
2. 공유 상태를 불변으로 만든다
3. 팩토리(캐시)를 통해서만 얻는다
4. 효과를 측정한다

## 장단점

**장점**
- 메모리 대폭 절감

**단점**
- 간접 참조
- 캐시가 커지면 해제 정책 필요

## 다른 패턴과의 관계
- 캐시는 Factory의 한 형태
- Singleton은 하나, Flyweight는 종류마다 하나

참고: [Refactoring.Guru](https://refactoring.guru/ko/design-patterns/flyweight)

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. HTTP 표준 헤더
`http-1.6.0/src/header/name.rs:44`

```rust
enum Repr<T> {
    Standard(StandardHeader),
    Custom(T),
}
```

**왜 이렇게 만들었나**
- 자주 쓰는 헤더 이름은 문자열 대신 enum 값으로 표현해 할당이 없습니다.
- 사용자 정의 헤더만 별도 문자열을 가집니다.

## 사례 2. Bytes의 공유 버퍼
`bytes-1.12.2/src/bytes.rs:101`

```rust
pub struct Bytes {
    ptr: *const u8,
    len: usize,
    data: AtomicPtr<()>,
    vtable: &'static Vtable,
}
```

**왜 이렇게 만들었나**
- 복제와 자르기가 데이터를 복사하지 않고 같은 버퍼를 가리킵니다.
- 버퍼 출처가 다양해 vtable로 복제·해제 방식을 고릅니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/map_markers.rs`](examples/map_markers.rs)

```sh
cargo run -p flyweight --example flyweight-example
```

| 볼 것 | 던질 질문 |
|---|---|
| KB와 MB 비교 | 아이콘 종류가 10만이면? |
| `entry().or_insert_with` | 아이콘은 언제 만들어지나? |
| `Rc` | 스레드에서 렌더링하려면? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p flyweight`로 라이브러리 계약을 확인합니다.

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
**똑같은 불변 데이터는 하나만 두고 공유한다.**

### 코넬 노트
#### Q. 공유 상태와 고유 상태는?
- 공유(intrinsic): `Style { color }`
- 고유(extrinsic): `position`

#### Q. 풀은 어떻게 찾고 만드는가?
```rust
self.styles.entry(color.into()).or_insert_with(|| Rc::new(Style { color: color.into() }))
```
- 있으면 재사용, 없으면 생성. 호출자는 `Rc::clone`을 받습니다.

#### Q. 남는 비용은?
- `entry`를 위해 `color.into()`가 **조회할 때마다** `String`을 만듭니다. `get`을 먼저 하면 줄일 수 있습니다. 좋은 개선 과제입니다.

### 요약
Flyweight는 중복이 많을 때만 이득입니다. 공유하는 값은 불변이어야 합니다. 측정 없이 적용하지 않습니다.

### 파인만식 설명
활자 인쇄에서 "가" 글자틀 하나를 여러 위치에 찍습니다.

### 암기 카드
<details><summary>Q. 같은 색 두 글자의 <code>style</code>은?</summary>같은 <code>Rc</code> (<code>Rc::ptr_eq</code>가 true)</details>
<details><summary>Q. 스레드 간 공유하려면?</summary><code>Arc</code></details>
