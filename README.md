<div align="center">

# ASCII Gaze

An interactive ASCII eye written in Rust.

Интерактивный ASCII-глаз, написанный на Rust.

![Rust](https://img.shields.io/badge/Rust-2024-orange?logo=rust)
![Platform](https://img.shields.io/badge/Platform-Linux-blue?logo=linux)
![License](https://img.shields.io/badge/License-MIT-green)
![Version](https://img.shields.io/badge/Version-1.0.0-purple)

[English](#english) | [Русский](#русский)

<img src="assets/themes/kanagawa.png" width="600">

</div>

---

# English

## About

ASCII Gaze is an interactive terminal application that renders
an animated ASCII eye in real time.

The eye follows your cursor, dynamically changes its pupil size,
and uses procedural textures and lighting to create a natural
visual effect directly in your terminal.

## Features

- Real-time ASCII rendering
- Mouse tracking via X11
- Smooth eye movement
- Blinking animation
- Dynamic pupil dilation
- Procedural iris textures
- Dynamic lighting and reflections
- Three gaze modes
- Five color themes
- System information display

## Themes

<table>
  <tr>
    <th colspan="2">Kanagawa (Default)</th>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="assets/themes/kanagawa.png" width="400">
    </td>
  </tr>
  <tr>
    <th>Purple</th>
    <th>Green</th>
  </tr>
  <tr>
    <td>
      <img src="assets/themes/purple.png" width="400">
    </td>
    <td>
      <img src="assets/themes/green.png" width="400">
    </td>
  </tr>
  <tr>
    <th>Red</th>
    <th>Mono</th>
  </tr>
  <tr>
    <td>
      <img src="assets/themes/red.png" width="400">
    </td>
    <td>
      <img src="assets/themes/mono.png" width="400">
    </td>
  </tr>
</table>

## Requirements

- Linux
- Rust and Cargo
- X11 for mouse tracking
- Terminal with ANSI color support
- Monospace font

## Installation

### Using Cargo

```bash
cargo install --git https://github.com/flinteus/ascii-gaze
```

### Install a specific release

```bash
cargo install --git https://github.com/flinteus/ascii-gaze --tag v1.0.0
```

### Build from source

```bash
git clone https://github.com/flinteus/ascii-gaze.git
cd ascii-gaze
cargo build --release
```

Run the executable:

```bash
./target/release/ascii-gaze
```

## Usage

Start ASCII Gaze:

```bash
ascii-gaze
```

### Gaze modes

| Mode | Description |
|------|-------------|
| `auto` | Automatic mode (default) |
| `mouse` | Follow the mouse cursor |
| `random` | Random eye movement |

```bash
ascii-gaze --mode mouse
```

```bash
ascii-gaze --mode random
```

### Color themes

| Theme | Description |
|-------|-------------|
| `kanagawa` | Default theme |
| `purple` | Purple theme |
| `green` | Green theme |
| `red` | Red theme |
| `mono` | Monochrome theme |

```bash
ascii-gaze --theme purple
```

### System information

```bash
ascii-gaze --fetch
```

Displays:

- Host
- Operating system
- Kernel
- CPU
- Window manager
- Shell
- RAM
- Uptime

### Combined options

```bash
ascii-gaze --mode mouse --theme kanagawa --fetch
```

### Help

```bash
ascii-gaze --help
```

Press `Ctrl+C` to exit.

## Technologies

| Technology | Purpose |
|------------|---------|
| Rust | Core application |
| Clap | Command-line interface |
| X11rb | Mouse tracking |
| Sysinfo | System information |
| Rand | Random movement |
| Ctrlc | Signal handling |
| Terminal Size | Terminal dimensions |

## License

This project is distributed under the MIT License.

See [LICENSE](LICENSE) for details.

---

# Русский

## О проекте

ASCII Gaze — интерактивное терминальное приложение,
которое отображает анимированный ASCII-глаз
в реальном времени.

Глаз следит за курсором мыши, динамически изменяет
размер зрачка и использует процедурные текстуры
и освещение для создания естественного визуального
эффекта прямо в терминале.

## Возможности

- ASCII-рендеринг в реальном времени
- Отслеживание курсора через X11
- Плавное движение глаза
- Анимация моргания
- Динамическое изменение размера зрачка
- Процедурные текстуры радужки
- Динамическое освещение и блики
- Три режима движения глаза
- Пять цветовых тем
- Отображение системной информации

## Цветовые темы

<table>
  <tr>
    <th colspan="2">Kanagawa (по умолчанию)</th>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="assets/themes/kanagawa.png" width="400">
    </td>
  </tr>
  <tr>
    <th>Purple</th>
    <th>Green</th>
  </tr>
  <tr>
    <td>
      <img src="assets/themes/purple.png" width="400">
    </td>
    <td>
      <img src="assets/themes/green.png" width="400">
    </td>
  </tr>
  <tr>
    <th>Red</th>
    <th>Mono</th>
  </tr>
  <tr>
    <td>
      <img src="assets/themes/red.png" width="400">
    </td>
    <td>
      <img src="assets/themes/mono.png" width="400">
    </td>
  </tr>
</table>

## Системные требования

- Linux
- Rust и Cargo
- X11 для отслеживания курсора
- Терминал с поддержкой ANSI-цветов
- Моноширинный шрифт

## Установка

### Через Cargo

```bash
cargo install --git https://github.com/flinteus/ascii-gaze
```

### Установка конкретной версии

```bash
cargo install --git https://github.com/flinteus/ascii-gaze --tag v1.0.0
```

### Сборка из исходного кода

```bash
git clone https://github.com/flinteus/ascii-gaze.git
cd ascii-gaze
cargo build --release
```

Запуск:

```bash
./target/release/ascii-gaze
```

## Использование

Запуск ASCII Gaze:

```bash
ascii-gaze
```

### Режимы движения

| Режим | Описание |
|-------|----------|
| `auto` | Автоматический режим (по умолчанию) |
| `mouse` | Отслеживание курсора мыши |
| `random` | Случайное движение глаза |

```bash
ascii-gaze --mode mouse
```

```bash
ascii-gaze --mode random
```

### Цветовые темы

| Тема | Описание |
|------|----------|
| `kanagawa` | Стандартная тема |
| `purple` | Фиолетовая тема |
| `green` | Зелёная тема |
| `red` | Красная тема |
| `mono` | Монохромная тема |

```bash
ascii-gaze --theme purple
```

### Системная информация

```bash
ascii-gaze --fetch
```

Отображаемая информация:

- Имя устройства
- Операционная система
- Версия ядра
- Процессор
- Оконный менеджер
- Командная оболочка
- Оперативная память
- Время работы системы

### Комбинирование параметров

```bash
ascii-gaze --mode mouse --theme kanagawa --fetch
```

### Справка

```bash
ascii-gaze --help
```

Для выхода нажмите `Ctrl+C`.

## Технологии

| Технология | Назначение |
|------------|------------|
| Rust | Основная логика приложения |
| Clap | Интерфейс командной строки |
| X11rb | Отслеживание курсора |
| Sysinfo | Системная информация |
| Rand | Случайное движение |
| Ctrlc | Обработка сигналов |
| Terminal Size | Размеры терминала |

## Лицензия

Проект распространяется под лицензией MIT.

Подробнее в файле [LICENSE](LICENSE).

---

<div align="center">

Made with Rust 🦀

[GitHub](https://github.com/flinteus/ascii-gaze)
·
[Releases](https://github.com/flinteus/ascii-gaze/releases)
·
[Report a bug](https://github.com/flinteus/ascii-gaze/issues)

</div>
