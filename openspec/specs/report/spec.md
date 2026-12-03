# report Specification

## Purpose

Определяет, что `cargo playbook` выводит после прогона для человека и
для скрипта или агента и с каким кодом завершается.

## Requirements

### Requirement: Строка текстового отчёта на каждый finding
В текстовом отчёте `cargo playbook` SHALL выводить на каждый finding
строку `<путь>:<строка>: <сообщение> [<правило>]`, где путь задан
относительно корня.

#### Scenario: Помощник ниже вызывающей функции
- **WHEN** в `src/lib.rs` `fn helper() {}` на строке 4 стоит ниже
  функции, которая вызывает его на строке 2
- **THEN** в отчёте есть строка
  `src/lib.rs:4: helper is declared below its first use at line 2
  [item-order]`

### Requirement: Строка о непроверенных правилах файла
Для файла с непроверенными правилами текстовый отчёт SHALL содержать
строку `<путь>: <правила через запятую> not checked: the file does not
parse` после строк его findings.

#### Scenario: Файл с маркером `syntax`
- **WHEN** единственный файл `src/lib.rs` содержит маркер `syntax` и не
  разбирается
- **THEN** отчёт содержит строку `src/lib.rs: file-size, file-api,
  item-order not checked: the file does not parse`

### Requirement: Итоговая строка
Текстовый отчёт SHALL заканчиваться строкой `cargo playbook: <число>
files checked, findings: <число>, unchecked rules: <число>`, в том
числе когда все числа, кроме числа файлов, равны нулю.

#### Scenario: Чистый workspace
- **WHEN** единственный файл `src/lib.rs` не нарушает правил
- **THEN** весь вывод — строка `cargo playbook: 1 files checked,
  findings: 0, unchecked rules: 0`

### Requirement: Порядок findings внутри файла
`cargo playbook` SHALL выводить findings одного файла в порядке правил:
`syntax`, `file-size`, `file-api`, `item-order`.

#### Scenario: Три правила в одном файле
- **WHEN** файл нарушает `file-size`, `file-api` и `item-order`
- **THEN** его строки в отчёте идут в порядке `file-size`, `file-api`,
  `item-order`

### Requirement: Отчёт в JSON
С `--format json` `cargo playbook` SHALL выводить один документ с полями
`files` (число файлов), `findings` (объекты с `file`, `line`, `rule`,
`message`) и `unchecked` (объекты с `file` и списком `rules`). Пустой
`unchecked` SHALL выводиться пустым массивом.

#### Scenario: Один finding
- **WHEN** в `src/lib.rs` одно нарушение `item-order`
- **THEN** документ содержит `files: 1`, один объект в `findings` и
  `unchecked: []`

#### Scenario: Непроверенные правила
- **WHEN** единственный файл `src/lib.rs` содержит маркер `syntax` и не
  разбирается
- **THEN** `unchecked` содержит объект с `file: "src/lib.rs"` и
  `rules: ["file-size", "file-api", "item-order"]`

### Requirement: Коды выхода
`cargo playbook` SHALL завершаться с кодом 0, если findings нет, с кодом
1, если они есть, и с кодом 2, если прогон не удался; в этом случае
сообщение SHALL выводиться в stderr с префиксом `cargo playbook: `.
Непроверенные правила SHALL NOT менять код выхода.

#### Scenario: Есть finding
- **WHEN** один файл нарушает `item-order`
- **THEN** прогон завершается с кодом 1

#### Scenario: Только непроверенные правила
- **WHEN** единственный файл содержит маркер `syntax` и не разбирается
- **THEN** прогон завершается с кодом 0

### Requirement: Список правил
С `--rules` `cargo playbook` SHALL выводить для каждого правила его имя,
описание с отступом и строку
`exempt a file: // cargo-playbook(<правило>): <reason>` и завершаться с
кодом 0, не проверяя файлы. Вместе с `--root`, `--format`,
`--max-code-lines` или `--max-visible-items` прогон с `--rules` SHALL
завершаться с кодом 2 и сообщением об ошибке аргументов, не выводя
список.

#### Scenario: Вывод `--rules`
- **WHEN** прогон запущен с `--rules`
- **THEN** вывод содержит строку `item-order` и строку
  `exempt a file: // cargo-playbook(file-size): <reason>`, а код выхода 0

#### Scenario: `--rules` с опцией проверки
- **WHEN** прогон запущен с `--rules --format json`
- **THEN** код выхода 2, список правил не выведен, а сообщение об
  ошибке называет `--format`
