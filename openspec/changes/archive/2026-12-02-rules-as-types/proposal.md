# Proposal

## Why

В `cargo playbook` будут приходить новые правила из
`rust/notes/custom-lints.md` playbook-а: публичные методы `impl` выше
приватных, правила о тестах, правила по всему workspace и по манифестам.
Сейчас одно правило лежит в пяти-шести местах доменного крейта и
бинарника, а вход ядра `check(text, limits)` принимает один файл, и
правило по workspace в него не помещается.

## What Changes

- Каждое правило становится структурой со своими настройками и
  реализацией trait-а `FileRule` в своём файле `rules/<имя>.rs`:
  `FileSize`, `FileApi`, `ItemOrder`.
- `Rule` остаётся enum-ом имён правил для маркеров, findings, JSON и
  `--rules`. Ручной `match` в `Rule::summary()` и ручной `Rule::ALL`
  уходят: описание лежит у правила, перебор вариантов даёт strum.
- Список правил `rules::file_rules(limits)` заменяет `match` в
  `FileCheck::verdict`. Новое правило по одному файлу добавляется новым
  файлом, вариантом `Rule` и строкой в этом списке.
- Ядро принимает все файлы workspace за один вызов:
  `check(files: &[SourceText], limits) -> Report`. Путь файла переходит
  из бинарника в `FileReport`.
- Маркеры исключения читаются один раз на файл (`Markers`), а не по
  разу на каждое правило.
- `src/app.rs` читает все файлы и вызывает `check` один раз,
  `src/report.rs` пишет отчёт из `Report`, а `--rules` выводит
  `describe()`.
- Отчёт, CLI, настройки в `Cargo.toml` и коды выхода не меняются.

## Capabilities

### New Capabilities

Нет.

### Modified Capabilities

Нет. Поведение, которое видит пользователь, не меняется, поэтому у
изменения нет delta-спецификаций, и в `.openspec.yaml` стоит
`skip_specs: true`.

## Impact

- Доменный крейт `domain/`: новая раскладка модулей (`rule.rs`,
  `report.rs`, `check.rs`, `source/`, `rules/`) и новый публичный API
  (`check`, `describe`, `Description`, `Limits`, `Rule`, `Finding`,
  `FileReport`, `Report`, `SourceText`).
- Бинарник: `src/app.rs` и `src/report.rs`. `src/cli.rs` и
  `src/config.rs` не меняются.
- Тесты доменного крейта переходят на новый вход `check`, ожидания
  остаются прежними.
- Зависимости не добавляются.
- Все тексты файлов во время прогона лежат в памяти одновременно. Для
  workspace это мегабайты, для дерева размером с реестр cargo — сотни
  мегабайт.
