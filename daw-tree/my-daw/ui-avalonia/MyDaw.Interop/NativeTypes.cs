using System.Runtime.InteropServices;

namespace MyDaw.Interop;

/// <summary>
/// Коды возврата, зеркальные `crates/daw-ffi/src/types.rs`.
/// </summary>
public static class DawStatus
{
    public const int Ok = 0;
    public const int NullPtr = -1;
    public const int InvalidArg = -2;
    public const int QueueFull = -3;
    public const int EmptyHistory = -4;
    public const int Busy = -5;
    public const int Panic = -99;
}

/// <summary>
/// Blittable-структура (32 байта), побайтно совпадающая с Rust `TelemetryFrame`.
/// </summary>
[StructLayout(LayoutKind.Sequential)]
public struct TelemetryFrameC
{
    public ulong SamplePos;
    public double Bpm;
    public float PeakLeft;
    public float PeakRight;
    public byte IsPlaying;
    public byte Reserved0;
    public byte Reserved1;
    public byte Reserved2;
    public byte Reserved3;
    public byte Reserved4;
    public byte Reserved5;
    public byte Reserved6;

    public readonly bool Playing => IsPlaying != 0;
}
