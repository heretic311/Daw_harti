// Парный пример вызова из C# / .NET через P/Invoke (иллюстративный фрагмент из переписки).
using System.Runtime.InteropServices;

internal static partial class NativeAudio
{
    private const string LibName = "audio_engine";

    // .NET сам подставит .dll, .so или .dylib под текущую ОС
    [LibraryImport(LibName)]
    public static partial nint engine_create();

    [LibraryImport(LibName)]
    public static partial void engine_set_gain(nint engine, float gain);

    [LibraryImport(LibName)]
    public static partial void engine_destroy(nint engine);
}
