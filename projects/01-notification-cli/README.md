# 01 — Notification CLI

Compose the existing chapter APIs into a command: validate a report, choose a
notification product and pricing rule, and render a receipt. Prerequisites:
[creation](../../chapters/01-creational/README.md),
[structure](../../chapters/02-structural/README.md), and
[behavior](../../chapters/03-behavioral/README.md).

From the workspace root, on stable Rust:

```sh
cargo +stable run --quiet -p notification-cli -- --channel email --title Release --message Ready --pricing discount
cargo +stable run --quiet -p notification-cli -- --help
cargo +stable test -p notification-cli
```

The first command prints:

```text
EMAIL: Release
Ready
Price: 90
```

`--channel email|sms`, `--title TEXT`, and `--message TEXT` are required.
`--pricing regular|discount` defaults to regular (100 teaching units); discount
is 90. Values are separate arguments, may contain Unicode, and cannot begin
with `--`. Quote text containing spaces. `--help` is a standalone command.
Unknown/duplicate options, missing values, unsupported selections, and blank
title/body produce stderr and exit 2, with no delivery on stdout. Success
exits 0. These factories format local strings; they do not contact a provider.

| Requirement | Pattern / original chapter API | Project boundary |
| --- | --- | --- |
| Select email or SMS | [Factory, chapter 01](../../chapters/01-creational/01-factory-method/src/lib.rs) | CLI selects a borrowed factory; factory owns its product |
| Require title and body | [Builder, chapter 01](../../chapters/01-creational/03-builder/src/lib.rs) | ReportBuilder validates before delivery |
| Substitute pricing | [Strategy, chapter 03](../../chapters/03-behavioral/01-strategy/src/lib.rs) | Regular or TenPercentOff through PricingStrategy |
| Coordinate a single send | [Facade, chapter 02](../../chapters/02-structural/05-facade/src/lib.rs) | Local NotificationFacade composes these notification APIs |

[src/lib.rs](src/lib.rs) owns argument parsing and the facade;
[src/main.rs](src/main.rs) owns process I/O and exit status.
[Command tests](tests/commands.rs) invoke the actual executable and check
receipts, Unicode, help, validation, and process failure behavior.

The order facade teaches orchestration but has inventory/payment invariants;
it is not repurposed here. No chapter API changes are needed. For one fixed
channel and rule, a function and enum are simpler than extensible traits.
Exercise: inject a third factory through `NotificationFacade::send`, test its
receipt, then add an explicit CLI selection. See the
[project lesson](../../docs/course/06-projects.md#notification-cli).

<!-- study-notes -->

---

## Study notes (Cornell)

### Q. 어떤 패턴이 어떤 요구를 맡는가?
- 채널 선택: Factory / 필수값: Builder / 가격: Strategy / 한 번의 전송: Facade

### Q. 오류는 어디서 끝나는가?
- 잘못된 인자는 stderr + exit 2, stdout에는 전달 결과가 없습니다.

### Q. 과설계가 되는 조건은?
- 채널과 규칙이 하나씩이면 함수와 enum으로 충분합니다.

## 요약
검증(Builder)이 전달(Facade)보다 먼저 일어나는 순서가 이 프로젝트의 핵심입니다. 패턴은 요구가 바뀌는 지점에만 있습니다.

## 발표·토론 (QEC)
| 질문 | 근거로 볼 곳 | 결론을 써 보기 |
|---|---|---|
| 왜 CLI 파싱은 패턴 없이 작성했는가? | `src/lib.rs` | |
| 세 번째 채널 추가 시 바뀌는 파일은? | `src/lib.rs`, `tests/commands.rs` | |
