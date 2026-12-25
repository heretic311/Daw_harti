# Полный архив кода и дерева папок (DAW на Rust + C# FFI)

Этот архив объединяет **весь код** и **все схемы дерева папок**, составленные в переписке:

- **`my-daw/`** — полный модульный каркас проекта (106 файлов):
  - ядро на **Rust** (`Cargo workspace`: `daw-core`, `daw-rt-protocol`, `daw-dsp`, `daw-plugin-host`, `daw-engine`, `daw-media`, `daw-midi`, `daw-project`, `daw-app`, `daw-ffi`);
  - встроенные плагины (`plugins/eq`, `plugins/compressor`, `plugins/synth`);
  - интеграционные тесты (`tests/`), утилита сборки (`xtask/`) и ресурсы (`assets/`);
  - графический интерфейс на **C# / Avalonia UI + SkiaSharp** через P/Invoke (`ui-avalonia/MyDaw.Interop` и `ui-avalonia/MyDaw.App`).
- **`examples/`** — все отдельные примеры кода из ответов выше:
  - `01_nih_plug_egui_gain_meter/` — минимальный аудиоплагин (громкость + пикметр) на `nih-plug` и `egui`;
  - `02_ringbuf_spsc/` — фрагмент работы с неблокирующим кольцевым буфером `ringbuf`;
  - `03_ffi_rust_csharp/` — базовый пример границы C ABI между Rust и C# (`[LibraryImport]`);
  - `04_cpal_audio_callback/` — схема регистрации `audio callback` в `cpal`;
  - `05_workspace_root_template/` — краткий шаблон корневого `Cargo.toml`.
- **`FOLDER_TREE.txt`** — точное фактическое дерево всех папок и файлов внутри этого архива.
- **`ARCHITECTURE_TREE_FULL.txt`** — полная концептуальная схема (включая альтернативный вариант UI на чистом Rust `daw-ui-vizia` и внутреннюю разбивку модулей).

## Быстрая проверка проекта `my-daw/`

```bash
cd my-daw
cargo test --workspace
cargo run -p xtask -- build-ffi
dotnet build ui-avalonia/MyDaw.Interop/MyDaw.Interop.csproj
```

Для сборки `ui-avalonia/MyDaw.App` подключите NuGet-пакеты (`Avalonia`, `Avalonia.Desktop`, `Avalonia.Themes.Fluent`, `SkiaSharp`), как описано в `my-daw/README.md`.

> Файлы внутри `examples/02_...`, `examples/04_...` и `examples/03_...` — это учебные/иллюстративные фрагменты из переписки, сохранённые отдельно, чтобы не смешивать их с основным рабочим workspace `my-daw/`.
