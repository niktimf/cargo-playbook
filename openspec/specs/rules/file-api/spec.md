# rules/file-api Specification

## Purpose

Правило `file-api` ограничивает число элементов верхнего уровня, которые
файл делает видимыми за своими пределами, чтобы у файла был маленький
API.

## Requirements

### Requirement: Файл с видимыми элементами сверх лимита получает finding
Если видимых элементов у файла больше лимита, `cargo playbook` SHALL
сообщать один finding `file-api` на строке 1 с текстом
`<число> visible items, the limit is <лимит>`. Файл, у которого видимых
элементов ровно столько, сколько лимит, SHALL проходить.

#### Scenario: Видимых элементов на один больше лимита
- **WHEN** файл объявляет шесть функций `pub(crate)`, а лимит равен 5
- **THEN** у файла один finding `file-api` на строке 1 с текстом
  `6 visible items, the limit is 5`

#### Scenario: Видимых элементов ровно по лимиту
- **WHEN** файл объявляет пять функций `pub(crate)`, а лимит равен 5
- **THEN** у файла нет findings

### Requirement: Считаются функции, типы, трейты, константы и static
`cargo playbook` SHALL считать видимым элементом функцию, `struct`,
`enum`, `union`, псевдоним типа, трейт, псевдоним трейта, константу и
`static` верхнего уровня с видимостью `pub`, `pub(crate)`, `pub(super)`
или `pub(in <путь>)`.

#### Scenario: Каждый вид элемента идёт в счёт
- **WHEN** файл объявляет `pub struct`, `pub(crate) enum`,
  `pub(super) union`, `pub type`, `pub trait`, `pub(crate) const`,
  `pub static` и `pub(in crate) fn`, а лимит равен 7
- **THEN** у файла finding `file-api` с текстом
  `8 visible items, the limit is 7`

### Requirement: Что не входит в API файла
`cargo playbook` SHALL NOT считать приватные элементы, в том числе с
`pub(self)` и `pub(in self)`, методы внутри `impl`, `pub use`, `pub mod`,
макросы и элементы верхнего уровня с `#[cfg(test)]` вместе со всем, что
внутри них. Элементы после тестового модуля SHALL считаться.

#### Scenario: Приватные элементы, методы, реэкспорты и модули
- **WHEN** файл объявляет три `pub mod`, три `pub use`, одну
  `pub struct` с шестью `pub`-методами в её `impl` и шесть приватных
  функций, а лимит равен 5
- **THEN** у файла нет findings

#### Scenario: `pub(self)` означает приватный элемент
- **WHEN** файл объявляет шесть функций `pub(self)` и одну `pub(in self)`,
  а лимит равен 5
- **THEN** у файла нет findings

#### Scenario: Элементы тестового модуля
- **WHEN** файл объявляет одну `pub`-функцию, модуль с `#[cfg(test)]` и
  шестью `pub`-функциями, а после него `pub`-функцию с `#[cfg(test)]`, и
  лимит равен 1
- **THEN** у файла нет findings

#### Scenario: Элемент после тестового модуля
- **WHEN** файл объявляет модуль с `#[cfg(test)]`, а после него две
  `pub`-функции, и лимит равен 1
- **THEN** у файла один finding `file-api` с текстом
  `2 visible items, the limit is 1`
