# Spec Delta

## REMOVED Requirements

### Requirement: Строка `// <правило>: <причина>` снимает правило с файла
**Reason**: Маркер старого вида похож на обычный комментарий, и такой
комментарий снимает правило с файла без ведома автора.
**Migration**: Строку `// <правило>: <причина>` заменить на
`// cargo-playbook(<правило>): <причина>`, например
`// file-api: the C ABI` на `// cargo-playbook(file-api): the C ABI`.

## ADDED Requirements

### Requirement: Маркер `cargo-playbook(<правило>)` снимает правило с файла
Если в файле есть строка комментария, которая после начальных пробелов
начинается с `// cargo-playbook(<правило>): ` и продолжается причиной,
`cargo playbook` SHALL NOT проверять этот файл по названному правилу. Это
действует для `syntax`, `file-size`, `file-api` и `item-order`, и
снимается только названное правило.

#### Scenario: Маркер `file-size`
- **WHEN** файл из 251 строки с константами при лимите 250 содержит
  строку `// cargo-playbook(file-size): generated table`
- **THEN** у файла нет findings

#### Scenario: Маркер с отступом
- **WHEN** строка маркера `file-size` начинается с четырёх пробелов
- **THEN** у файла нет finding-а `file-size`

#### Scenario: Маркер снимает только своё правило
- **WHEN** файл из 251 строки с константами при лимите 250 и с шестью
  функциями `pub` содержит только маркер
  `// cargo-playbook(file-size): generated`
- **THEN** у файла есть finding `file-api` и нет finding-а `file-size`

#### Scenario: Маркер внутри блочного комментария
- **WHEN** файл из 251 строки с константами при лимите 250 содержит
  блочный комментарий `/* .. */`, внутри которого стоит строка
  `// cargo-playbook(file-size): generated table`
- **THEN** у файла нет finding-а `file-size`

### Requirement: Старый вид маркера правило не снимает
`cargo playbook` SHALL NOT считать маркером строку `// <правило>:
<причина>` без `cargo-playbook(..)`: это обычный комментарий, даже если
он начинается с имени правила.

#### Scenario: Маркер старого вида
- **WHEN** файл из 251 строки с константами при лимите 250 содержит
  строку `// file-size: generated table`
- **THEN** у файла есть finding `file-size`

#### Scenario: Комментарий, который начинается с имени правила
- **WHEN** файл, который не разбирается, содержит комментарий
  `// syntax: gen blocks are unstable`
- **THEN** у файла есть finding `syntax`

## MODIFIED Requirements

### Requirement: Маркер без причины не действует
`cargo playbook` SHALL NOT считать маркером строку, в которой после
`// cargo-playbook(<правило>):` нет причины или причина начинается с
пробела.

#### Scenario: Пустая причина
- **WHEN** файл из 251 строки с константами при лимите 250 содержит
  строку `// cargo-playbook(file-size):`
- **THEN** у файла есть finding `file-size`

#### Scenario: Причина с пробелом в начале
- **WHEN** файл из 251 строки с константами при лимите 250 содержит
  строку `// cargo-playbook(file-size):  generated` с двумя пробелами
  после двоеточия
- **THEN** у файла есть finding `file-size`

### Requirement: Маркер стоит на своей строке
`cargo playbook` SHALL NOT считать маркером комментарий после кода на той
же строке.

#### Scenario: Маркер после кода
- **WHEN** файл из 251 строки с константами при лимите 250 содержит
  строку `const LAST: u8 = 0; // cargo-playbook(file-size): generated`
- **THEN** у файла есть finding `file-size`

### Requirement: Маркер внутри строкового литерала не действует
`cargo playbook` SHALL NOT считать маркером строку, которая лежит внутри
строкового литерала, обычного или raw, даже если она начинается с
`// cargo-playbook(<правило>): <причина>`. Если текст файла не делится на
токены, `cargo playbook` SHALL читать маркеры по всем строкам файла.

#### Scenario: Маркер в тестовых данных
- **WHEN** выше тестового модуля стоит 251 строка с константами при
  лимите 250, а в тестовом модуле raw-строка `r#".."#` содержит строку
  `// cargo-playbook(file-size): generated table`
- **THEN** у файла есть finding `file-size`

#### Scenario: Маркер в обычной многострочной строке
- **WHEN** файл из 251 строки с константами при лимите 250 содержит
  константу со строкой в кавычках, одна из строк которой —
  `// cargo-playbook(file-size): generated table`
- **THEN** у файла есть finding `file-size`

#### Scenario: Файл, который не делится на токены
- **WHEN** файл содержит маркер
  `// cargo-playbook(syntax): broken on purpose` и незакрытую фигурную
  скобку
- **THEN** у файла нет findings, а непроверенными перечислены
  `file-size`, `file-api` и `item-order`
