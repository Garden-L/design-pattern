# 06. Iterator

> 내부 구조를 숨기고 하나씩 건넵니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
컬렉션의 표현을 노출하지 않고 순회합니다.

## 문제
페이지 API를 쓰는 곳마다 커서와 다음 페이지 요청을 반복하면 마지막 페이지 처리에서 실수합니다.

## 해결책
`Iterator`를 구현해 필요할 때만 다음 페이지를 가져옵니다.

## 구조

```mermaid
sequenceDiagram
    호출자->>Pages: next()
    alt 버퍼가 비었음
        Pages->>API: fetch(cursor)
        API-->>Pages: page
    end
    Pages-->>호출자: item
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 컬렉션 내부 구조를 **공개하지 않고** 순회를 제공해야 함

**권장** (리뷰에서 판단)
- 지연 생성·무한 수열
- 호출자가 인덱스를 관리함

**쓰지 않음**
- `Vec`/슬라이스로 충분: `.iter()` 반환

**코드로 강제하기**
- `impl Iterator`를 반환해 내부 타입을 숨김

## 구현 방법
1. 순회 상태를 구조체에 둔다
2. `next`를 구현한다
3. 실패 가능하면 항목을 `Result`로 한다
4. 끝 조건을 명확히 한다

## 장단점

**장점**
- 지연 평가
- `take`, `filter` 등 조합 재사용

**단점**
- 중간 상태 때문에 디버깅이 어려움
- 비동기에는 별도 방식 필요

## 다른 패턴과의 관계
- Composite 순회
- 지연 생성은 Proxy와 비슷

참고: [Refactoring.Guru](https://refactoring.guru/ko/design-patterns/iterator)

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. serde의 SeqAccess
`serde_core-1.0.230/src/de/mod.rs:1749`

```rust
pub trait SeqAccess<'de> {
    type Error: Error;
    fn next_element_seed<T>(&mut self, seed: T) -> Result<Option<T::Value>, Self::Error>
    where
        T: DeserializeSeed<'de>;
    fn next_element<T>(&mut self) -> Result<Option<T>, Self::Error>
    where
        T: Deserialize<'de>,
    {
        self.next_element_seed(PhantomData)
    }
    fn size_hint(&self) -> Option<usize> {
        None
    }
```

**왜 이렇게 만들었나**
- 배열을 먼저 모두 읽지 않고 원소를 하나씩 건넵니다.
- 읽기가 실패할 수 있어 `Iterator` 대신 `Result<Option<T>>`를 돌려주는 자체 계약을 씁니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/paged_api.rs`](examples/paged_api.rs)

```sh
cargo run -p iterator --example iterator-example
```

| 볼 것 | 던질 질문 |
|---|---|
| `take(3)` | 몇 페이지를 요청했나? |
| 빈 페이지 | `next`가 끝나는가? |
| 중간 실패 | 반복자는 계속되어야 하나? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p iterator`로 라이브러리 계약을 확인합니다.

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
**내부 구조를 드러내지 않고 하나씩 꺼낸다.**

### 코넬 노트
#### Q. `Cursor`의 구조는?
```rust
pub struct Cursor<'a, T> { items: &'a [T], position: usize }
fn next(&mut self) -> Option<&'a T> {
    let item = self.items.get(self.position)?;
    self.position += 1;
    Some(item)
}
```

#### Q. 수명 `'a`의 의미는?
- 돌려준 참조는 `Cursor`가 아니라 **원본 슬라이스**만큼 삽니다. 순회 중 원본 수정은 컴파일 오류입니다.

#### Q. `FusedIterator`는 무엇을 약속하는가?
- 한 번 `None`이면 계속 `None`.

#### Q. 표준 trait을 구현해 얻는 것은?
- `for`, `map`, `filter`, `collect` 전부.

### 요약
러스트의 Iterator는 언어 표준 패턴입니다. 실무에서는 슬라이스의 `iter()`로 충분하며, 직접 구현은 순회 상태가 특별할 때 합니다.

### 파인만식 설명
책갈피입니다. 책은 그대로 두고 어디까지 읽었는지만 기억합니다.

### 암기 카드
<details><summary>Q. 필수 구현 메서드는?</summary><code>next</code>와 연관 타입 <code>Item</code></details>
<details><summary>Q. <code>iter</code>와 <code>into_iter</code>(Vec)의 차이?</summary>빌림 vs 소유권 이동</details>
