# Spec Delta

## MODIFIED Requirements

### Requirement: Что не считается использованием
`cargo playbook` SHALL NOT считать использованием функции `.имя` (вызов
метода, поле) и `имя:` (поле в литерале), использованием типа —
`Другой::Имя` (вариант или ассоциированный элемент), а использованием
вообще — имя в комментарии, в строке и в объявлении `use`.

#### Scenario: Метод и поле с именем помощника
- **WHEN** функция выше `fn helper()` вызывает метод `totals.helper()`,
  читает поле `copy.helper` и пишет литерал `Totals { helper: 1 }`
- **THEN** у файла нет findings

#### Scenario: Путь через другой тип
- **WHEN** функция выше `struct Detail` пишет `Category::Detail`
- **THEN** у файла нет findings

#### Scenario: Имя в комментарии и строке
- **WHEN** функция выше `fn helper()` упоминает `helper` только в
  doc-комментарии, обычном комментарии и строковом литерале
- **THEN** у файла нет findings

#### Scenario: Объявление `use`
- **WHEN** `use self::{Detail as Alias};` стоит выше `struct Detail`, а
  других упоминаний `Detail` выше объявления нет
- **THEN** у файла нет findings
