# my-daw (Rust Core + C# / Avalonia GUI via FFI)

Стартовый каркас кроссплатформенной DAW с жёстким разделением слоёв:
- **Сердце (DSP, проект, аудиограф, MIDI, медиа, хостинг плагинов)** — Cargo workspace на **Rust**.
- **Граница взаимодействия** — тонкий C ABI крейт `crates/daw-ffi` (`cdylib`), вызываемый из C# через `[LibraryImport]` (P/Invoke).
- **GUI** — решение .NET / **Avalonia UI + SkiaSharp** в папке `ui-avalonia/`.

> Скелет компилируется на стороне Rust (`cargo check`, `cargo test`) и `MyDaw.Interop` (`dotnet build`) **без внешних зависимостей**: в коде уже реализованы базовый SPSC ring buffer, выровненная структура телеметрии, Undo/Redo, оффлайн-рендер и рабочий FFI-мост с `SafeHandle` и `catch_unwind`.

## Быстрый старт

### 1. Сборка Rust-ядра и FFI-библиотеки

```bash
# Проверка всех крейтов и запуск unit/интеграционных тестов
cargo test --workspace

# Сборка динамической библиотеки daw_ffi (.dll / .so / .dylib)
cargo build --release -p daw-ffi

# Автоматизация через xtask (сборка + копирование daw_ffi в ui-avalonia/libs)
cargo run -p xtask -- build-ffi
```

### 2. Подготовка C# / Avalonia GUI

```bash
# Проверка чистого FFI-слоя (без внешних NuGet)
dotnet build ui-avalonia/MyDaw.Interop/MyDaw.Interop.csproj

# Подключение актуальных пакетов в MyDaw.App (один раз)
cd ui-avalonia/MyDaw.App
dotnet add package Avalonia
dotnet add package Avalonia.Desktop
dotnet add package Avalonia.Themes.Fluent
dotnet add package SkiaSharp
cd ../..

# Сборка всего .NET решения
dotnet build ui-avalonia/MyDaw.sln
```

### 3. Рекомендуемые внешние крейты при развитии

Добавляйте их по мере необходимости в соответствующие крейты (не в `daw-engine`, если это I/O/GUI!):
- `daw-rt-protocol`: `rtrb`, `triple_buffer`, `basedrop`, `atomic_float`
- `daw-dsp`: `fundsp`, `rustfft`, `realfft`, `rubato`, `signalsmith-stretch`
- `daw-plugin-host`: `clack-host`
- `daw-engine`: `cpal`
- `daw-media`: `symphonia`, `hound`, `flacenc`
- `daw-midi`: `midir`, `midly`, `midi-msg`
- `daw-project`: `serde`, `serde_json`
- `daw-ffi` (build-dependencies): `csbindgen` (для автогенерации `NativeMethods.g.cs`)
- `plugins/*`: `nice-plug`, `vizia-plug` (для экспорта встроенных эффектов как VST3/CLAP)

## Границы зависимостей

```text
ui-avalonia (C# / Main UI Thread)
   └── P/Invoke (C ABI, только по событиям и 60-120 Гц, НЕ на каждый семпл)
       └── daw-ffi (cdylib, catch_unwind)
           └── daw-app (headless-координатор)
               ├── daw-project (документ, Undo/Redo, сериализация)
               ├── daw-media   (фоновые кодеки, кэш вейвформ)
               ├── daw-midi    (порты, парсинг .mid)
               └── daw-engine  [HARD REAL-TIME]
                   ├── daw-dsp
                   ├── daw-plugin-host
                   ├── daw-rt-protocol (lock-free SPSC, телеметрия)
                   └── daw-core
```

**Запрещено:**
- подключать `daw-media`, `daw-project`, `serde`, `tokio` или GUI в `daw-dsp` и `daw-engine`;
- использовать `Mutex`, `RwLock`, `malloc`/`free` и файловый I/O внутри audio callback;
- пробрасывать `panic!` из Rust через `extern "C"` в C#;
- вызывать функции FFI внутри посемплового цикла.
