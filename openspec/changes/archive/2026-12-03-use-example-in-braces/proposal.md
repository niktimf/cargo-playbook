# Proposal

## Why

Сценарий «Объявление `use`» требования «Что не считается использованием»
записан как `use self::Detail as Alias;`. В нём `Detail` стоит после пути
`self::`, а такое имя правило не считает использованием по тому же
требованию (`Другой::Имя`), поэтому пример проходит, даже если `use`
считается пользователем типа. Если в правиле убрать исключение для
`use`, все примеры `item-order` проходят, в том числе тест этого
сценария. Пример со скобками `use self::{Detail as Alias};` ставит перед
`Detail` скобку, и такой файл проходит только благодаря исключению для
`use`.

## What Changes

- Сценарий «Объявление `use`» в `rules/item-order` записывается с
  `use self::{Detail as Alias};` вместо `use self::Detail as Alias;`.
- Тест `a_use_declaration_is_not_a_use` проверяет тот же файл.
- Поведение `cargo playbook` не меняется: файл со скобками и сейчас
  проходит без findings.

## Capabilities

### New Capabilities

Нет.

### Modified Capabilities

- `rules/item-order`: в требовании «Что не считается использованием»
  меняется пример сценария «Объявление `use`».

## Impact

- `openspec/specs/rules/item-order/spec.md` после архивации.
- `checks/tests/integration_tests/item_order.rs`, тест
  `a_use_declaration_is_not_a_use`.
- Код правила не меняется, отчёт на реестре cargo остаётся прежним.
