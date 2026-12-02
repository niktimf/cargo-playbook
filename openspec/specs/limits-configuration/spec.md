# limits-configuration Specification

## Purpose

Определяет, откуда `cargo playbook` берёт лимиты правил `file-size` и
`file-api` и какие настройки отклоняет, чтобы ошибка в настройке не
прошла незамеченной.

## Requirements

### Requirement: Лимиты по умолчанию
Без настроек `cargo playbook` SHALL использовать лимит 250 строк кода
для `file-size` и 5 видимых элементов для `file-api`.

#### Scenario: Корень без `Cargo.toml`
- **WHEN** под корнем нет `Cargo.toml`, а файл содержит 251 строку кода
- **THEN** у файла finding `file-size` с текстом
  `251 code lines, the limit is 250`

### Requirement: Лимиты из `Cargo.toml` корня
`cargo playbook` SHALL читать ключи `max-code-lines` и
`max-visible-items` из таблицы `[workspace.metadata.playbook]`
`Cargo.toml` в корне, а для ключа, которого там нет, — из
`[package.metadata.playbook]`.

#### Scenario: Лимит из `[workspace.metadata.playbook]`
- **WHEN** в `Cargo.toml` корня `max-code-lines = 1` в
  `[workspace.metadata.playbook]`, а файл содержит две строки кода
- **THEN** у файла finding с текстом `2 code lines, the limit is 1`

#### Scenario: Ключ workspace важнее ключа пакета
- **WHEN** `max-code-lines = 3` в `[workspace.metadata.playbook]` и
  `max-code-lines = 1` в `[package.metadata.playbook]`, а файл содержит
  две строки кода
- **THEN** у файла нет findings

### Requirement: Командная строка важнее `Cargo.toml`
Опции `--max-code-lines` и `--max-visible-items` SHALL заменять
одноимённые ключи из `Cargo.toml`.

#### Scenario: Опция поднимает лимит из манифеста
- **WHEN** в `[package.metadata.playbook]` `max-code-lines = 1`, файл
  содержит две строки кода, и прогон запущен с `--max-code-lines 2`
- **THEN** прогон завершается с кодом 0

### Requirement: Неверная настройка прерывает прогон
`cargo playbook` SHALL завершаться с кодом 2, если в таблице настроек
есть неизвестный ключ или если лимит равен 0 в `Cargo.toml` или в
командной строке.

#### Scenario: Опечатка в ключе
- **WHEN** в `[workspace.metadata.playbook]` стоит `max-lines = 3`
- **THEN** прогон завершается с кодом 2, а сообщение в stderr содержит
  `unknown field`

#### Scenario: Нулевой лимит в манифесте
- **WHEN** в `[workspace.metadata.playbook]` стоит `max-code-lines = 0`
- **THEN** прогон завершается с кодом 2, а сообщение в stderr содержит
  `nonzero`

#### Scenario: Нулевой лимит в командной строке
- **WHEN** прогон запущен с `--max-code-lines 0`
- **THEN** прогон завершается с кодом 2
