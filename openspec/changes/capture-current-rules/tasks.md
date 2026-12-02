# Tasks

Задачи покрывают тестами сценарии спецификаций, для которых теста ещё
нет. Остальные сценарии уже проверяют тесты в
`domain/tests/integration_tests/` и `tests/integration_tests/run.rs`.
Каждый новый тест идёт через публичный API: `check` в доменном крейте
или запуск бинарника в `tests/integration_tests/run.rs`.

Если новый тест падает, значит, спецификация описывает не то, что делает
код. Код в этом изменении не правится: расхождение решается с автором, а
спецификация или тест исправляются по его решению.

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

## Workflow follow-up

- Заархивировать изменение (`/openspec-archive-change`), когда автор
  примет результат: спецификации лягут в `openspec/specs/`.
- После архивации выполнять `rules-as-types`: его задачи опираются на
  тесты этого изменения.
