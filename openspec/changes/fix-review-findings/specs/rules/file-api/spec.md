# Spec Delta

## MODIFIED Requirements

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
