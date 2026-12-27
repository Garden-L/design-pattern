# 03. Composite

> 하나와 묶음을 같은 방식으로 다룹니다.

**순서:** 1부 개념 → 2부 오픈소스 → 3부 예제·실습·복습

---

# 1부. 기본 개념

## 의도
객체를 트리로 구성하고 부분과 전체를 같은 계약으로 사용합니다.

## 문제
본부 안에 팀이 있고 팀 안에 직원이 있습니다. 비용 합계를 낼 때마다 깊이별 반복문을 쓰면 조직이 바뀔 때 코드가 바뀝니다.

## 해결책
직원과 부서가 모두 `Unit`을 구현하고, 부서는 자식에게 위임합니다.

## 구조

```mermaid
classDiagram
    class Unit {
        <<trait>>
        +cost()
    }
    Unit <|.. Employee
    Unit <|.. Department
    Department o-- Unit : members
```

## 도입 판단 기준

> 업계 표준이 아니라 이 강의에서 제안하는 팀 규칙입니다. 숫자 기준은 팀에 맞게 조정하세요.

**필수** (하나라도 해당하면 적용)
- 깊이가 정해지지 않은 트리를 다루고, 잎과 가지에 같은 연산을 함

**권장** (리뷰에서 판단)
- 외부에서 노드 종류를 추가함

**쓰지 않음**
- 깊이가 고정됨
- 노드 종류가 닫혀 있음: 재귀 `enum`
- 목록이면 충분함

**코드로 강제하기**
- 공통 trait만 받는 `push`를 둠

## 구현 방법
1. 공통 연산을 trait으로 정한다
2. 잎을 구현한다
3. 가지는 `Vec<Box<dyn Unit>>`을 갖고 위임한다
4. 종류가 닫혀 있으면 enum을 검토한다

## 장단점

**장점**
- 깊이에 무관한 호출
- 새 노드 추가가 쉬움

**단점**
- 특정 자식에만 있는 기능을 다루기 어려움
- 깊은 재귀의 스택

## 다른 패턴과의 관계
- 순회에 Visitor와 Iterator
- 조립에 Builder

참고: [Refactoring.Guru](https://refactoring.guru/ko/design-patterns/composite)

---

# 2부. 오픈소스는 어떻게, 왜 이렇게 만들었나

코드는 설치된 crate 소스에서 가져왔고 주석과 속성 줄은 뺐습니다. 일부만 보여 주므로 그대로 컴파일되지 않습니다. **원리는 코드를 읽고 해석한 것**이며 📄는 원본 문서에 적힌 내용입니다.

## 사례 1. axum Router의 합치기
`axum-0.8.9/src/routing/mod.rs:209`

```rust
pub fn nest(self, path: &str, router: Router<S>) -> Self {
    if path.is_empty() || path == "/" {
        panic!("Nesting at the root is no longer supported. Use merge instead.");
    }
    let RouterInner {
        path_router,
        fallback_router,
        default_fallback,
        catch_all_fallback: _,
    } = router.into_inner();
    tap_inner!(self, mut this => {
        panic_on_err!(this.path_router.nest(path, path_router));
        if !default_fallback {
            panic_on_err!(this.fallback_router.nest(path, fallback_router));
```

**왜 이렇게 만들었나**
- 하위 `Router`를 붙인 결과도 `Router`라서 몇 번이든 중첩할 수 있습니다.
- 팀별로 라우터를 따로 만들고 마지막에 합치는 구조가 가능합니다.

---

# 3부. 예제·실습·복습

## 강의 예제
[`examples/permission_tree.rs`](examples/permission_tree.rs)

```sh
cargo run -p composite --example composite-example
```

| 볼 것 | 던질 질문 |
|---|---|
| `cost`가 자식 타입을 안 물음 | 인턴 타입을 더하면? |
| `print`의 `depth` | 왜 계약에 넣었나? |
| `cost()`를 반복 호출 | 큰 트리에서 비용은? |

## 실습
1. 예제를 실행하기 전에 출력을 예상해 봅니다.
2. 위 질문에 답한 뒤 코드를 바꿔 확인합니다.
3. [`exercise/`](exercise/)의 TODO를 구현합니다.
4. `cargo test -p composite`로 라이브러리 계약을 확인합니다.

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
**하나와 여럿을 같은 인터페이스로 다룬다.**

### 코넬 노트
#### Q. 구조는?
- 잎 `Text`, 가지 `Group { children: Vec<Box<dyn Node>> }`, 공통 계약 `Node::render`

#### Q. 재귀는 어디서 일어나는가?
```rust
self.children.iter().map(|child| child.render()).collect()
```
- 자식이 `Group`이면 다시 자기 `render`를 부릅니다. 호출자는 깊이를 모릅니다.

#### Q. 러스트 소유권이 주는 이점은?
- 자식은 부모가 하나만 소유합니다. `Box` 트리에서는 순환이 생기지 않습니다.

### 요약
Composite는 트리를 재귀로 처리합니다. 열린 확장이면 trait, 닫힌 종류면 `enum Node { Text(String), Group(Vec<Node>) }`가 낫습니다.

### 파인만식 설명
폴더 안에 파일도 폴더도 넣을 수 있고, "크기 알려 줘"는 둘 다에게 물을 수 있습니다.

### 암기 카드
<details><summary>Q. 재귀 타입에 <code>Box</code>/<code>Vec</code>가 필요한 이유?</summary>크기를 컴파일 때 정하기 위해</details>
<details><summary>Q. 빈 <code>Group</code>의 결과는?</summary>빈 문자열</details>
