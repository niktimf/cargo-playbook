# rules/item-order Specification

## Purpose

Правило `item-order` требует, чтобы файл читался сверху вниз: тип и
функция-помощник объявлены выше первого использования, а inherent `impl`
стоит сразу за своим типом.

## Requirements

### Requirement: Тип объявлен выше первого использования
Если `struct`, `enum`, `union`, трейт, псевдоним трейта или псевдоним
типа объявлен ниже типа, `impl` или свободной функции, которые его
используют, `cargo playbook` SHALL сообщать finding `item-order` на
строке имени типа с текстом
`<имя> is declared below its first use at line <строка использования>`.

#### Scenario: Тип ошибки ниже метода, который его возвращает
- **WHEN** `impl Invoice` на строках 3–7 возвращает `TotalError` в
  сигнатуре на строке 4, а `pub struct TotalError;` стоит на строке 9
- **THEN** у файла один finding `item-order` на строке 9 с текстом
  `TotalError is declared below its first use at line 4`

### Requirement: Функция-помощник выше функции, которая её вызывает
Если свободная функция объявлена ниже свободной функции, которая её
использует, `cargo playbook` SHALL сообщать finding `item-order` на
строке имени помощника. Использование из типа или из `impl` SHALL NOT
давать finding: clippy `arbitrary_source_item_ordering` ставит свободные
функции после всех типов и `impl`.

#### Scenario: Помощник ниже вызывающей функции
- **WHEN** `fn caller()` на строке 1 вызывает `helper()`, а
  `fn helper() {}` стоит на строке 5
- **THEN** у файла один finding `item-order` на строке 5

#### Scenario: Помощник ниже `impl`, который его вызывает
- **WHEN** метод в `impl Sum` вызывает `helper()`, а `fn helper()` стоит
  ниже `impl`
- **THEN** у файла нет findings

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

### Requirement: Тип может стоять ниже `const`, `static`, `macro_rules!` и `mod`
`const`, `static`, определение макроса (`macro_rules!`), модуль, `extern
crate` и блок `extern`, которые используют тип, объявленный ниже, SHALL
NOT давать finding
`item-order`: clippy `arbitrary_source_item_ordering` ставит эти элементы
выше типов, и тип над ними нарушил бы его порядок. Вызов макроса на месте
элемента SHALL считаться использованием: clippy упорядочивает элементы, в
которые он раскрывается.

#### Scenario: Константа выше своего типа
- **WHEN** `pub const DEFAULT: Limit = Limit(5);` стоит выше
  `pub struct Limit(pub u8);`
- **THEN** у файла нет findings

#### Scenario: Определение макроса выше типа
- **WHEN** `macro_rules! limit` с телом `Limit(5)` стоит выше
  `pub struct Limit(pub u8);`
- **THEN** у файла нет findings

#### Scenario: Вызов макроса выше типа
- **WHEN** вызов `make_fn!(five, Limit);`, который раскрывается в
  функцию, стоит выше `pub struct Limit(pub u8);`
- **THEN** у файла finding `item-order` на строке `pub struct Limit`

#### Scenario: Модуль выше типа
- **WHEN** `pub mod make { use super::*; .. }` с функцией, которая
  возвращает `Limit(5)`, стоит выше `pub struct Limit(pub u8);`
- **THEN** у файла нет findings

### Requirement: Типы, которые используют друг друга, стоят в любом порядке
Если тип использует тип, объявленный ниже, а тот или `impl` блоки сразу
за ним используют первый тип, `cargo playbook` SHALL NOT сообщать
finding: оба типа не могут стоять выше друг друга.

#### Scenario: Дерево и узел
- **WHEN** `struct Tree` с полем `Option<Box<Node>>` стоит выше
  `struct Node` с полем `Box<Tree>`
- **THEN** у файла нет findings

### Requirement: Inherent `impl` стоит сразу за своим типом
Если между типом и его inherent `impl` ниже стоит что-то кроме других
`impl` того же типа, `cargo playbook` SHALL сообщать finding `item-order`
на строке `impl` с текстом `impl <имя> is not right after its type
(line <строка типа>): line <строка> stands between`. Тип берётся по
последнему сегменту пути. `impl` типа, не объявленного в файле, SHALL
NOT давать finding.

#### Scenario: Другой тип между типом и его `impl`
- **WHEN** `pub struct Invoice;` на строке 1, `pub struct Line;` на
  строке 3 и `impl Invoice {}` на строке 5
- **THEN** у файла один finding `item-order` на строке 5 с текстом
  `impl Invoice is not right after its type (line 1): line 3 stands
  between`

#### Scenario: Trait `impl` между типом и его inherent `impl`
- **WHEN** за `struct Invoice;` стоит `impl std::fmt::Display for
  Invoice`, а за ним `impl Invoice {}`
- **THEN** у файла нет findings

#### Scenario: `impl` типа из другого файла
- **WHEN** файл содержит `struct Line;` и ниже `impl Invoice {}`, а
  `Invoice` в файле не объявлен
- **THEN** у файла нет findings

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

### Requirement: Строка элемента — строка его имени или ключевого слова
`cargo playbook` SHALL указывать в finding-е строку имени типа или
функции и строку слова `impl` для `impl`, а не строку атрибута или
doc-комментария над элементом.

#### Scenario: Тип с doc-комментарием и атрибутом
- **WHEN** у типа, объявленного ниже первого использования, на строке 5
  doc-комментарий, на строке 6 `#[derive(Debug)]`, а имя на строке 7
- **THEN** finding `item-order` указывает на строку 7
