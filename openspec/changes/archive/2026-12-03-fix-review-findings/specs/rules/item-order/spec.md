# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Проверяются только элементы верхнего уровня над тестами`
- TO: `### Requirement: Элементы с #[cfg(test)] не проверяются`

## MODIFIED Requirements

### Requirement: Что не считается использованием
`cargo playbook` SHALL NOT считать использованием функции `.имя` (вызов
метода, поле) и `имя:` (поле в литерале), использованием функции и
типа — имя после пути `Другой::Имя` (вариант, ассоциированный элемент,
элемент другого модуля), а использованием вообще — имя в комментарии, в
строке и в объявлении `use` верхнего уровня. Имя перед `::`, имя после
`self::` и имя в `use` внутри тела функции SHALL считаться
использованием.

#### Scenario: Метод и поле с именем помощника
- **WHEN** функция выше `fn helper()` вызывает метод `totals.helper()`,
  читает поле `copy.helper` и пишет литерал `Totals { helper: 1 }`
- **THEN** у файла нет findings

#### Scenario: Путь через другой тип
- **WHEN** функция выше `struct Detail` пишет `Category::Detail`
- **THEN** у файла нет findings

#### Scenario: Вызов функции другого типа или модуля
- **WHEN** функция выше `fn helper()` вызывает `Other::helper()`
- **THEN** у файла нет findings

#### Scenario: Вызов с turbofish
- **WHEN** `fn caller()` на строке 1 вызывает `helper::<u8>()` на строке
  2, а `fn helper<T>() {}` стоит на строке 5
- **THEN** у файла один finding `item-order` на строке 5 с текстом
  `helper is declared below its first use at line 2`

#### Scenario: Путь через `self`
- **WHEN** `fn make() -> self::Detail` на строке 1 стоит выше
  `struct Detail;` на строке 5
- **THEN** у файла один finding `item-order` на строке 5 с текстом
  `Detail is declared below its first use at line 1`

#### Scenario: Имя в комментарии и строке
- **WHEN** функция выше `fn helper()` упоминает `helper` только в
  doc-комментарии, обычном комментарии и строковом литерале
- **THEN** у файла нет findings

#### Scenario: Объявление `use`
- **WHEN** `use self::{Detail as Alias};` стоит выше `struct Detail`, а
  других упоминаний `Detail` выше объявления нет
- **THEN** у файла нет findings

#### Scenario: `use` внутри функции
- **WHEN** `fn pick()` на строке 1 содержит `use self::Detail::*;` на
  строке 2, а `enum Detail` стоит на строке 6
- **THEN** у файла один finding `item-order` на строке 6 с текстом
  `Detail is declared below its first use at line 2`

### Requirement: Элементы с #[cfg(test)] не проверяются
`cargo playbook` SHALL NOT проверять порядок элементов верхнего уровня с
атрибутом `#[cfg(test)]` и того, что внутри них: такой элемент ничего не
объявляет и ничего не использует. Элементы без атрибута SHALL
проверяться, где бы ни стоял тестовый модуль. Элемент с атрибутом между
типом и его inherent `impl` SHALL считаться стоящим между ними, кроме
`impl` того же типа: он, как любой другой `impl` типа, finding-а SHALL
NOT давать. Порядок методов внутри `impl` SHALL NOT проверяться.

#### Scenario: Помощник внутри тестового модуля
- **WHEN** внутри модуля с `#[cfg(test)]` функция вызывает функцию,
  объявленную ниже неё
- **THEN** у файла нет findings

#### Scenario: Метод ниже метода, который его вызывает
- **WHEN** внутри `impl` метод `first` вызывает `Self::second`, а
  `second` объявлен ниже
- **THEN** у файла нет findings

#### Scenario: Тестовый модуль в начале файла
- **WHEN** файл начинается с `#[cfg(test)] mod support;` на строках 1-2,
  `fn caller()` на строке 4 вызывает `helper()` на строке 5, а
  `fn helper() {}` стоит на строке 8
- **THEN** у файла один finding `item-order` на строке 8 с текстом
  `helper is declared below its first use at line 5`

#### Scenario: Тестовый модуль между типом и его `impl`
- **WHEN** `struct Invoice;` на строке 1, `#[cfg(test)] mod tests {}` на
  строках 3-4 и `impl Invoice {}` на строке 6
- **THEN** у файла один finding `item-order` на строке 6 с текстом
  `impl Invoice is not right after its type (line 1): line 4 stands
  between`

#### Scenario: Тестовый `impl` между типом и его `impl`
- **WHEN** за `struct Invoice;` стоит `impl Default for Invoice` с
  атрибутом `#[cfg(test)]`, а за ним `impl Invoice {}`
- **THEN** у файла нет findings
