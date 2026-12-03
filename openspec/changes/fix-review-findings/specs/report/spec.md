# Spec Delta

## MODIFIED Requirements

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
