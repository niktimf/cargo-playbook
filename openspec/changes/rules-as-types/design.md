# Design

## Context

Исходная ревизия `7d1b006`. Мотивация — в proposal.md, раздел Why.
Поведение программы описано в `openspec/specs/`, и это изменение его не
меняет.

Как устроен доменный крейт сейчас:

- `rule.rs`: `Rule` (имена правил) с ручным `match` в `summary()` и
  ручным массивом `Rule::ALL`, `Finding`.
- `check.rs`: `Limits`, `Verdict`, `FileReport`, `FileCheck` с `match`
  по паре «результат разбора + правило», вход `check(text, limits)`.
- `size.rs`: проверки `file-size` и `file-api` свободными функциями.
- `item_order/`: проверка `item-order`, `Kind` в `kind.rs`, а `Mention`,
  `Declaration`, `Entry` и `Entries` в `mod.rs`.
- `source.rs`: `Source` и `SourceItem` (элементы над тестовым модулем и
  их токены), `is_marked`.
- `tokens.rs`: `Token` и `flatten`.

Ограничения:

- Доменный крейт без I/O: `domain/clippy.toml` запрещает время, файлы,
  потоки и окружение.
- Лимиты из шаблона playbook: 250 строк кода и 5 видимых элементов на
  файл (`cargo playbook` проверяет свои исходники в CI), 4 параметра на
  функцию, `dead_code` и `-D warnings` в CI.
- Проверка поведения: тесты по `openspec/specs/` и отчёт на реестре
  cargo (`~/.cargo/registry/src/*`, на 2026-12-02 — 14 402 файла).
  Реестр пополняется между прогонами, поэтому отчёты и время сравниваются
  запуском release-бинарника `7d1b006` и новой сборки подряд на одном
  содержимом, а не с отчётом, сохранённым раньше.

## Goals / Non-Goals

**Goals:**

- Проверка, описание и настройки правила лежат в одном файле
  `rules/<имя>.rs` или каталоге `rules/<имя>/`.
- Новое правило по одному файлу добавляется новым файлом, вариантом
  `Rule` и строкой в `rules::file_rules`.
- Вход ядра — все файлы workspace за один вызов.

**Non-Goals:**

- Новые правила.
- Trait `WorkspaceRule` и манифесты во входе. Trait без реализаций
  отклонит `dead_code`, поэтому он появится с первым правилом по
  workspace.
- Тестовый код в разобранном файле: появится с первым правилом о
  тестах.
- Параллельная обработка файлов.
- Исправление маркера внутри строкового литерала (сейчас он действует).
  Это отдельное изменение после этого: `Markers` из этого изменения даёт
  ему место.

## Decisions

### Раскладка

```text
domain/src/
  lib.rs           реэкспорт публичного API
  rule.rs          enum Rule, trait FileRule
  report.rs        Finding, FileReport, Report
  check.rs         Limits, Verdict, check()
  source/
    mod.rs         SourceText, SourceFile, SourceItem, разбор файла
    markers.rs     Markers
    tokens.rs      Token, flatten
  rules/
    mod.rs         file_rules(), describe(), Description
    file_size.rs   FileSize
    file_api.rs    FileApi
    item_order/    ItemOrder и нынешние Kind, Mention, Declaration,
                   Entry, Entries
```

### Правило — тип с `impl FileRule`, набор — список `Box<dyn FileRule>`

```rust
pub(crate) trait FileRule {
    /// The name of the rule: its marker and its findings.
    fn rule(&self) -> Rule;
    /// What the rule asks for, in one line.
    fn summary(&self) -> &'static str;
    /// The places where `file` breaks the rule.
    fn check(&self, file: &SourceFile) -> Vec<Finding>;
}
```

Правило — структура со своими настройками, например
`FileSize { max_lines: NonZeroUsize }`. `rules::file_rules(limits:
Limits) -> Vec<Box<dyn FileRule>>` создаёт правила в порядке `FileSize`,
`FileApi`, `ItemOrder`: этот порядок сейчас задаёт `Rule::ALL`, и в нём
же идут findings в отчёте.

Почему так: код снаружи вызывает у правил только общие методы (имя,
описание, проверку) и ни в одном месте не ветвится по конкретному
правилу. Карточка «Собственный trait» skill-а rust-domain-modeling для
такого случая выбирает общий trait и `Box<dyn Trait>`.

Рассмотренные альтернативы:

- enum над типами правил (`enum FileRule { FileSize(FileSize), .. }`,
  как `Printer` в ripgrep). Отклонён: правило читалось бы в двух
  файлах, а `rules/mod.rs` рос бы на три-четыре строки-переходника на
  правило. Переход на него остаётся механическим, если понадобится
  сопоставление с конкретным правилом или свой тип фактов у правила по
  workspace;
- один вход по файлу и правила с общей сигнатурой без trait-а.
  Отклонён: правило по workspace потребовало бы менять API между
  крейтами.

### `Rule` остаётся enum-ом имён

`Rule` (`Syntax`, `FileSize`, `FileApi`, `ItemOrder`) получает строки от
strum: `Display`, `IntoStaticStr`, `EnumString` в kebab-case, `EnumIter`
вместо `Rule::ALL`. `summary()` уходит в реализации `FileRule`. Имя
правила остаётся типизированным в `Finding`, в тестах и при разборе
маркеров. Альтернатива — имя строкой `&'static str` в `FileRule`.
Отклонена: опечатки в тестах проходили бы компиляцию, а уникальность
имён держалась бы только тестом.

### Ядро принимает все файлы

```rust
pub fn check(files: &[SourceText], limits: Limits) -> Report
```

`SourceText { path: PathBuf, text: String }`, `Report { files:
Vec<FileReport> }`, у `FileReport` появляется поле `path`. Порядок
файлов в отчёте тот же, что во входе. Файлы обрабатываются по очереди:
дерево `syn` в памяти держится только для текущего файла.

Альтернатива — итератор, который читает файлы по мере обхода. Отклонена:
чтение и его ошибки остаются в бинарнике, а итератор с I/O внутри ядра
это смешал бы.

### Ход проверки одного файла

1. `Markers::read(text)`.
2. Разбор в `SourceFile`.
3. Вердикт `syntax`, если файл не помечен маркером `syntax`: при ошибке
   разбора `Ran` с `Finding::syntax`, иначе `Ran` без findings.
4. Вердикт каждого правила из `file_rules`, кроме помеченных маркером:
   `Ran(rule.check(&file))` для разобранного файла, иначе
   `NotRun(rule)`.
5. Сбор в `FileReport` через нынешний `FromIterator<Verdict>`.

`syntax` не получает `FileRule`: его вход — результат разбора, а не
`SourceFile`. Описание `syntax` лежит константой внутри `describe()`,
единственной функции, которая его читает (карточка «Константы рядом с
местом использования»).

### Маркеры читаются один раз

`Markers::read` один раз проходит по строкам и собирает множество
правил, помеченных строкой `// <правило>: <причина>`. Имя разбирается
через `EnumString`. Маркером не считается то же, что не считается
сейчас: строка без причины, причина с пробелом в начале, лишний пробел
после `//`, неизвестное имя.

### Список правил для `--rules`

`describe() -> Vec<Description>` в `rules/mod.rs`, где `Description {
rule: Rule, summary: &'static str }`: сначала `syntax`, потом правила из
`file_rules(Limits::DEFAULT)`. Тексты описаний переносятся из
`Rule::summary()` без изменений, поэтому вывод `--rules` не меняется.

### Бинарник

`src/app.rs` читает все файлы в `Vec<SourceText>` и вызывает `check` один
раз. `src/report.rs` пишет отчёт из `Report`: структура `Checked`
уходит, `write_rules` выводит `describe()`. `src/cli.rs` и
`src/config.rs` не меняются.

### Тесты

- Тесты доменного крейта идут через `check` с одним `SourceText`.
  Помощник в `domain/tests/integration_tests/main.rs` собирает вход и возвращает
  единственный `FileReport`. Ожидания не меняются.
- Новый тест: каждый вариант `Rule`, кроме `Syntax`, встречается в
  `file_rules` ровно один раз.

## Risks / Trade-offs

- [Отчёт меняется незаметно для тестов] -> после каждого коммита отчёты
  release-бинарника `7d1b006` и новой сборки, запущенных подряд на одном
  содержимом реестра, совпадают байт в байт.
- [Прогон замедляется: `dyn`-вызовы, сбор маркеров, путь в каждом
  `FileReport`] -> медиана времени новой сборки на реестре не больше
  медианы `7d1b006` плюс 5%, прогоны идут по очереди.
- [Тексты всех файлов в памяти одновременно] -> для workspace это
  мегабайты. Если понадобятся деревья размером с реестр, бинарник
  перейдёт на чтение по мере обхода без смены API ядра.
- [Правило возвращает из `rule()` чужое имя после копирования] -> тест
  на то, что каждый вариант `Rule` встречается в списке ровно один раз.
- [Правилу по workspace понадобится свой тип фактов, который не
  помещается в `dyn`] -> переход на enum над типами правил: правила уже
  лежат в своих файлах.
- [`dyn FileRule` и будущий `rayon`] -> bounds `Send + Sync` добавятся
  вместе с параллельностью.
- [`check.rs` подходит к лимиту в 250 строк] -> `Verdict` и сбор
  `FileReport` уходят в свой модуль.

## Migration Plan

Изменение внутреннее: CLI, настройки и формат отчёта прежние. Каждый
коммит проходит `ci/check.sh` и не меняет отчёт на реестре, поэтому
откат — `git revert` любого коммита из серии.
