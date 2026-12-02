# rules/syntax Specification

## Purpose

Правило `syntax` требует, чтобы файл разбирался как Rust: остальные
правила читают его синтаксическое дерево и без него не работают.

## Requirements

### Requirement: Файл, который не разбирается, получает один finding `syntax`
`cargo playbook` SHALL сообщать о файле, который не разбирается как
Rust, ровно одним finding-ом правила `syntax`. Строка finding-а — строка,
на которой разбор остановился, текст — сообщение парсера.

#### Scenario: Незакрытая скобка в объявлении функции
- **WHEN** файл содержит `fn ok() {}`, пустую строку и `fn broken( {` на
  строке 3
- **THEN** у файла один finding `syntax` на строке 3

### Requirement: Правила неразобранного файла попадают в непроверенные
Для файла, который не разбирается, `cargo playbook` SHALL перечислять в
непроверенных каждое из правил `file-size`, `file-api` и `item-order`,
которое файл не снимает своим маркером. Findings этих правил у такого
файла нет.

#### Scenario: Файл без маркеров не разбирается
- **WHEN** файл не разбирается и не содержит маркеров
- **THEN** непроверенными перечислены `file-size`, `file-api` и
  `item-order`, а единственный finding — `syntax`

#### Scenario: Маркер правила убирает его из непроверенных
- **WHEN** файл не разбирается и содержит маркеры
  `// cargo-playbook(syntax): gen blocks are unstable` и
  `// cargo-playbook(file-size): generated`
- **THEN** непроверенными перечислены только `file-api` и `item-order`

### Requirement: Маркер `syntax` снимает только finding `syntax`
Маркер `syntax` SHALL убирать finding `syntax` у файла, который не
разбирается, и SHALL NOT убирать остальные правила из непроверенных.

#### Scenario: Файл с синтаксисом, которого парсер не знает
- **WHEN** файл содержит маркер
  `// cargo-playbook(syntax): gen blocks are unstable` и функцию с
  блоком `gen { yield 1; }`
- **THEN** у файла нет findings, а непроверенными перечислены
  `file-size`, `file-api` и `item-order`
