# Proposal

## Why

Маркер `// <правило>: <причина>` похож на обычный комментарий. Автор
кода, который работает с файлами, может написать
`// file-size: the size the server reports, in bytes`, и `cargo playbook`
молча перестанет проверять этот файл на длину. Такое совпадение уже есть
в реестре cargo: комментарий `// syntax: ...` в `time-macros` снимает с
файла правило `syntax`. Маркер должен выглядеть так, чтобы обычный
комментарий с него не начинался.

## What Changes

- **BREAKING** Маркер принимает вид `// cargo-playbook(<правило>):
  <причина>`, например `// cargo-playbook(file-size): generated lookup
  table`. Старый вид `// file-size: <причина>` больше не снимает правило.
- `--rules` подсказывает новый вид: `exempt a file:
  // cargo-playbook(file-size): <reason>`.
- Версия пакетов поднимается до 0.2.0, команда установки в README
  ссылается на тег `v0.2.0`.
- Остальные правила маркеров не меняются: нужна причина без пробела в
  начале, маркер стоит на своей строке, строка внутри строкового литерала
  маркером не считается.

## Capabilities

### New Capabilities

Нет.

### Modified Capabilities

- `exemption-markers`: новый вид маркера; старый вид и обычный
  комментарий с именем правила правило не снимают.
- `rules/syntax`: сценарии с маркерами записаны в новом виде.
- `report`: строка-подсказка в `--rules` показывает новый вид.

## Impact

- `checks/src/rule.rs`, `checks/src/source/markers.rs`, `src/report.rs`.
- Тесты с маркерами в `checks/tests/integration_tests/` и
  `tests/integration_tests/run.rs`, README.
- Playbook закрепляет `cargo-playbook` тегом `v0.1.0`, поэтому сейчас у
  него ничего не ломается. При переходе на `v0.2.0` в playbook нужно
  переписать три маркера в `rust/reference/ffi/src/` (`status.rs`,
  `guard.rs`, `abi.rs`) и описание маркеров в
  `skills/rust-project-tooling/SKILL.md`. Тег `v0.2.0` ставит и
  публикует автор.
