# ASCII Gaze

[English](#ascii-gaze) · [Русский](#русский)

An animated ASCII eye for your terminal, written in Rust. It follows your mouse cursor, blinks, and dynamically adjusts its pupil size. Optionally, it displays live system information alongside the eye.

![Version](https://img.shields.io/badge/version-1.0.0-blue)
![Rust](https://img.shields.io/badge/Rust-2024-orange)
![Platform](https://img.shields.io/badge/platform-Linux%20%2F%20X11-lightgrey)
![License](https://img.shields.io/badge/license-MIT-green)

<!-- Add a recorded demo here: ![Demo](assets/demo.gif) -->

## Features

- Real-time mouse tracking relative to the eye's center.
- Smooth gaze movement and blinking.
- Dynamic pupil dilation based on cursor distance.
- Procedural ASCII rendering and lighting.
- Three gaze modes: automatic, mouse, and random.
- Five color themes.
- Optional system information with periodic updates.

## Installation

### Requirements

- Linux and an X11 session for mouse tracking.
- A terminal with ANSI true-color support for the intended colors.
- A recent stable Rust toolchain and Cargo for building from source.

### Build from source

```sh
git clone https://github.com/flinteus/ascii-gaze.git
cd ascii-gaze
cargo build --release --locked
./target/release/ascii-gaze
```

### Install with Cargo

```sh
cargo install --path . --locked
```

Run `ascii-gaze` from your terminal. Ensure `~/.cargo/bin` is on your PATH.

## Usage

```sh
ascii-gaze
ascii-gaze --mode mouse
ascii-gaze --mode random
ascii-gaze --fetch
ascii-gaze --mode mouse --fetch --theme kanagawa
```

| Option | Description | Default |
| --- | --- | --- |
| `--mode <MODE>` | Select `auto`, `mouse`, or `random` | `auto` |
| `--fetch` | Display system information | Disabled |
| `--theme <THEME>` | Select a color theme | `kanagawa` |
| `--help` | Display available options | — |

Press **Ctrl+C** to exit.

### Gaze modes

| Mode | Behavior |
| --- | --- |
| `auto` | Track the cursor when available; otherwise use random gaze. |
| `mouse` | Follow the mouse cursor. |
| `random` | Move the gaze automatically without cursor tracking. |

### Themes

| Theme | Style |
| --- | --- |
| `kanagawa` | Muted blue, inspired by Kanagawa |
| `purple` | Purple |
| `green` | Green |
| `red` | Red |
| `mono` | Monochrome |

### System information

Enable `--fetch` to display the hostname, operating system, kernel, CPU, window manager, shell, RAM usage, and uptime.

## Development

```sh
cargo fmt --check
cargo clippy -- -D warnings
cargo test
cargo build --release --locked
```

## Platform support

Mouse tracking uses X11. Native Wayland cursor tracking, macOS, and Windows are not advertised as supported platforms for this release.

## License

Distributed under the [MIT License](LICENSE).

---

## Русский

[English](#ascii-gaze) · [Русский](#русский)

ASCII Gaze — анимированный ASCII-глаз для терминала, написанный на Rust. Он следит за курсором мыши, моргает и динамически изменяет размер зрачка. Дополнительно может отображать системную информацию в реальном времени.

### Возможности

- Отслеживание курсора относительно центра глаза.
- Плавное движение взгляда и моргание.
- Сужение и расширение зрачка в зависимости от расстояния до курсора.
- Процедурный ASCII-рендеринг и освещение.
- Три режима движения взгляда: автоматический, мышь и случайный.
- Пять цветовых тем.
- Отображение системной информации с периодическим обновлением.

### Установка

**Требования:** Linux, сессия X11 для отслеживания курсора, терминал с поддержкой ANSI True Color и актуальная стабильная версия Rust с Cargo для сборки из исходников.

#### Сборка из исходников

```sh
git clone https://github.com/flinteus/ascii-gaze.git
cd ascii-gaze
cargo build --release --locked
./target/release/ascii-gaze
```

#### Установка через Cargo

```sh
cargo install --path . --locked
```

После установки запускай `ascii-gaze` из терминала. Убедись, что `~/.cargo/bin` добавлен в PATH.

### Использование

```sh
ascii-gaze
ascii-gaze --mode mouse
ascii-gaze --mode random
ascii-gaze --fetch
ascii-gaze --mode mouse --fetch --theme kanagawa
```

| Аргумент | Описание | По умолчанию |
| --- | --- | --- |
| `--mode <MODE>` | Выбор режима: `auto`, `mouse` или `random` | `auto` |
| `--fetch` | Отображение системной информации | Выключено |
| `--theme <THEME>` | Выбор цветовой темы | `kanagawa` |
| `--help` | Список доступных аргументов | — |

Для выхода нажми **Ctrl+C**.

#### Режимы взгляда

| Режим | Поведение |
| --- | --- |
| `auto` | Следит за курсором, если это возможно, иначе использует случайное движение. |
| `mouse` | Следит за курсором мыши. |
| `random` | Автоматически перемещает взгляд без отслеживания курсора. |

#### Цветовые темы

| Тема | Стиль |
| --- | --- |
| `kanagawa` | Приглушённый синий в стиле Kanagawa |
| `purple` | Фиолетовый |
| `green` | Зелёный |
| `red` | Красный |
| `mono` | Монохромный |

#### Системная информация

Аргумент `--fetch` включает отображение имени компьютера, операционной системы, версии ядра, процессора, оконного менеджера, оболочки, использования оперативной памяти и времени работы системы.

### Разработка

```sh
cargo fmt --check
cargo clippy -- -D warnings
cargo test
cargo build --release --locked
```

### Поддерживаемые платформы

Для отслеживания курсора используется X11. Нативное отслеживание курсора в Wayland, а также поддержка macOS и Windows не заявлены для этой версии.

### Лицензия

Проект распространяется под лицензией [MIT](LICENSE).
