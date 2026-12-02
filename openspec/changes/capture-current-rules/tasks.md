# Tasks

Задачи покрывают тестами сценарии спецификаций, для которых теста ещё
нет. Остальные сценарии уже проверяют тесты в
`domain/tests/integration_tests/` и `tests/integration_tests/run.rs`.
Каждый новый тест идёт через публичный API: `check` в доменном крейте
или запуск бинарника в `tests/integration_tests/run.rs`.

Если новый тест падает, значит, спецификация описывает не то, что делает
код. В группах 2–4 код не правится: расхождение решается с автором, а
спецификация или тест исправляются по его решению. Код меняется только в
группе 6.

## 1. Подготовка

- [x] 1.1 Закоммитить настройку OpenSpec (`openspec/`, `.agents/skills/`,
  `.claude/skills/`) и артефакты изменений `capture-current-rules` и
  `rules-as-types`; проверка: `openspec validate --all --strict`
  проходит, `git status` чистый

## 2. Правила по одному файлу

- [x] 2.1 `rules/syntax`: файл без маркеров, который не разбирается,
  перечисляет `file-size`, `file-api` и `item-order` в непроверенных;
  проверка: тест в `domain/tests/integration_tests/syntax.rs` проходит
- [x] 2.2 `rules/file-size`: элемент после тестового модуля не считается;
  проверка: тест в `domain/tests/integration_tests/size.rs` проходит
- [x] 2.3 `rules/file-api`: пять видимых элементов при лимите 5 проходят,
  а каждый вид элемента (`struct`, `enum`, `union`, `type`, трейт,
  `const`, `static`, `pub(in crate)` функция) идёт в счёт; проверка: два
  теста в `domain/tests/integration_tests/size.rs` проходят
- [x] 2.4 `rules/item-order`: объявление `use` не считается
  использованием, `impl` типа из другого файла не даёт finding, порядок
  методов внутри `impl` не проверяется, finding указывает на строку имени
  ниже doc-комментария и атрибута; проверка: четыре теста в
  `domain/tests/integration_tests/item_order.rs` проходят

## 3. Маркеры

- [x] 3.1 `exemption-markers`: маркер с отступом действует, маркер
  снимает только своё правило, причина с пробелом в начале не действует,
  маркер после кода на той же строке не действует; проверка: четыре теста
  в `domain/tests/integration_tests/size.rs` проходят

## 4. Запуск бинарника

- [x] 4.1 `source-discovery`: файлы во вложенных `src` проверяются, файлы
  в отчёте идут в порядке путей, файл не в UTF-8 даёт код 2 и сообщение
  с `reading` и путём; проверка: три теста в
  `tests/integration_tests/run.rs` проходят
- [x] 4.2 `limits-configuration`: без `Cargo.toml` действует лимит 250,
  ключ `[workspace.metadata.playbook]` важнее ключа
  `[package.metadata.playbook]`, `--max-code-lines 0` даёт код 2;
  проверка: три теста в `tests/integration_tests/run.rs` проходят
- [x] 4.3 `report`: findings одного файла идут в порядке `file-size`,
  `file-api`, `item-order`; проверка: тест в
  `tests/integration_tests/run.rs` проходит

## 5. Итоговая проверка

- [x] 5.1 Прогнать `ci/check.sh` и закоммитить тесты одним коммитом;
  проверка: CI проходит, `git status` чистый

## 6. Элементы выше типов в `item-order`

- [x] 6.1 В `item-order` не считать `const`, `static`, определения
  макросов и модули использованием типа, а вызов макроса считать; проверка:
  четыре теста из сценариев требования «Тип может стоять ниже `const`,
  `static`, `macro_rules!` и `mod`» проходят в
  `domain/tests/integration_tests/item_order.rs`, прежние тесты не
  меняются
- [x] 6.2 Обновить описание `item-order` в `--rules` и в README;
  проверка: тест `--rules` проходит, README называет исключение
- [x] 6.3 Сравнить отчёт release-сборки на реестре cargo с отчётом до
  группы 6; проверка: findings `item-order` только пропадают, и каждый
  пропавший — тип, который выше него используют только `const`,
  `static`, определение макроса, модуль или блок `extern`
- [x] 6.4 Прогнать `ci/check.sh` и закоммитить с trailer-ом
  `Skill-Gap: core rule on item order vs clippy
  arbitrary_source_item_ordering`; проверка: CI проходит, `git status`
  чистый

- [ ] 6.5 В `file-api` считать `pub(self)` и `pub(in self)` приватными;
  проверка: тест сценария «`pub(self)` означает приватный элемент»
  проходит в `domain/tests/integration_tests/size.rs`, CI проходит,
  отчёт на реестре меняется только в findings `file-api` у файлов с
  `pub(self)`, коммит без trailer-а `Skill-Gap`

## Workflow follow-up

- Заархивировать изменение (`/openspec-archive-change`), когда автор
  примет результат: спецификации лягут в `openspec/specs/`.
- После архивации выполнять `rules-as-types`: его задачи опираются на
  тесты этого изменения.
