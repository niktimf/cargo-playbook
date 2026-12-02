# Spec Delta

## MODIFIED Requirements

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
