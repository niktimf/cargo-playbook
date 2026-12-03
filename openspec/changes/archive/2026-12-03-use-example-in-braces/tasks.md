# Tasks

Перед коммитом проходит `ci/check.sh`.

## 1. Пример сценария «Объявление `use`»

- [x] 1.1 Записать в тесте `a_use_declaration_is_not_a_use` файл
  `use self::{Detail as Alias};\n\nstruct Detail;\n`; проверка: тест
  проходит на текущем коде и падает, если в правиле `use` считать
  пользователем типа
- [x] 1.2 Прогнать `ci/check.sh`; проверка: CI проходит, отчёт на
  реестре cargo совпадает с `f27db5f`

## Workflow follow-up

- Заархивировать изменение: дельта ляжет в `rules/item-order`.
