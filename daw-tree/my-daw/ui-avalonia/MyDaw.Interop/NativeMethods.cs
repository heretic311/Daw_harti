using System.Runtime.InteropServices;

namespace MyDaw.Interop;

/// <summary>
/// Сигнатуры P/Invoke к Rust-библиотеке `daw_ffi` (.dll / .so / .dylib).
/// `[LibraryImport]` генерирует код маршалинга на этапе компиляции (поддерживает Native AOT).
/// </summary>
internal static partial class NativeMethods
{
    private const string LibName = "daw_ffi";

    [LibraryImport(LibName)]
    internal static partial DawAppSafeHandle daw_app_create(double sampleRate);

    [LibraryImport(LibName)]
    internal static partial void daw_app_destroy(nint handle);

    [LibraryImport(LibName)]
    internal static partial int daw_transport_play(DawAppSafeHandle handle);

    [LibraryImport(LibName)]
    internal static partial int daw_transport_stop(DawAppSafeHandle handle);

    [LibraryImport(LibName)]
    internal static partial int daw_transport_set_bpm(DawAppSafeHandle handle, double bpm);

    [LibraryImport(LibName)]
    internal static partial int daw_mixer_set_master_gain_db(DawAppSafeHandle handle, float gainDb);

    [LibraryImport(LibName, StringMarshalling = StringMarshalling.Utf8)]
    internal static partial ulong daw_project_add_track(DawAppSafeHandle handle, string nameUtf8);

    [LibraryImport(LibName)]
    internal static partial int daw_project_undo(DawAppSafeHandle handle);

    [LibraryImport(LibName)]
    internal static partial int daw_project_redo(DawAppSafeHandle handle);

    [LibraryImport(LibName)]
    internal static partial int daw_telemetry_poll(DawAppSafeHandle handle, out TelemetryFrameC outFrame);

    [LibraryImport(LibName)]
    internal static unsafe partial int daw_engine_render_offline_test(
        DawAppSafeHandle handle,
        nuint frames,
        float* outInterleaved);
}
