# Spec Delta

## MODIFIED Requirements

### Requirement: Список правил
С `--rules` `cargo playbook` SHALL выводить для каждого правила его имя,
описание с отступом и строку
`exempt a file: // cargo-playbook(<правило>): <reason>` и завершаться с
кодом 0, не проверяя файлы.

#### Scenario: Вывод `--rules`
- **WHEN** прогон запущен с `--rules`
- **THEN** вывод содержит строку `item-order` и строку
  `exempt a file: // cargo-playbook(file-size): <reason>`, а код выхода 0
