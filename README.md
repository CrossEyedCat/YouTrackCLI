# YouTrack CLI

CLI-инструмент на Rust для взаимодействия с YouTrack API. Позволяет управлять issues, проектами и получать информацию о пользователе прямо из командной строки.

## Установка

### Требования

- Rust 1.70 или выше
- Cargo (обычно устанавливается вместе с Rust)

### Сборка

```bash
cargo build --release
```

После сборки исполняемый файл будет находиться в `target/release/youtrack.exe` (Windows) или `target/release/youtrack` (Linux/macOS).

### Установка в систему

```bash
cargo install --path .
```

## Конфигурация

Перед использованием необходимо настроить подключение к YouTrack:

```bash
# Настроить URL и токен
youtrack config --url https://your-youtrack-instance.com --token YOUR_TOKEN

# Или настроить по отдельности
youtrack config --url https://your-youtrack-instance.com
youtrack config --token YOUR_TOKEN
```

Конфигурация сохраняется в файл конфигурации:
- Windows: `%APPDATA%\youtrack-cli\config.toml`
- Linux/macOS: `~/.config/youtrack-cli/config.toml`

### Альтернативные способы настройки

Вы также можете использовать переменные окружения:

```bash
export YOUTRACK_URL=https://your-youtrack-instance.com
export YOUTRACK_TOKEN=YOUR_TOKEN
```

Или передавать параметры напрямую в команды:

```bash
youtrack --url https://your-youtrack-instance.com --token YOUR_TOKEN me
```

## Использование

### Команды

#### Конфигурация

```bash
# Просмотр текущей конфигурации
youtrack config

# Настройка URL
youtrack config --url https://your-youtrack-instance.com

# Настройка токена
youtrack config --token YOUR_TOKEN
```

#### Информация о пользователе

```bash
# Получить информацию о текущем пользователе
youtrack me
```

#### Работа с Issues

```bash
# Получить issue по ID
youtrack issue get PROJ-123

# Создать новую issue
youtrack issue create --project PROJ --summary "Новая задача" --description "Описание задачи"

# Поиск issues
youtrack issue search "State: Unresolved" --limit 10

# Обновить issue
youtrack issue update PROJ-123 --summary "Обновленный заголовок" --description "Новое описание"
```

#### Работа с проектами

```bash
# Список всех проектов
youtrack project list

# Получить информацию о проекте
youtrack project get PROJ
```

## Получение токена доступа

1. Откройте ваш YouTrack instance
2. Перейдите в Settings → Users → Personal Tokens
3. Создайте новый токен
4. Скопируйте токен и используйте его при настройке CLI

## Примеры использования

### Создание issue из командной строки

```bash
youtrack issue create --project TEST --summary "Bug: проблема с формой" --description "Описание проблемы..."
```

### Поиск незавершенных задач

```bash
youtrack issue search "State: Unresolved Assignee: me" --limit 20
```

### Получение информации о конкретной задаче

```bash
youtrack issue get TEST-42
```

## Разработка

### Запуск в режиме разработки

```bash
cargo run -- issue get PROJ-123
```

### Запуск тестов

```bash
cargo test
```

### Проверка кода

```bash
cargo clippy
cargo fmt
```

## Структура проекта

```
youtrack-cli/
├── src/
│   ├── main.rs      # Главный файл и CLI интерфейс
│   ├── api.rs       # Клиент для работы с YouTrack API
│   ├── config.rs    # Управление конфигурацией
│   └── cli.rs       # Обработка CLI команд
├── Cargo.toml       # Зависимости и метаданные проекта
└── README.md        # Документация
```

## Лицензия

MIT

