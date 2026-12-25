using Microsoft.Win32.SafeHandles;

namespace MyDaw.Interop;

internal sealed class DawAppSafeHandle : SafeHandleZeroOrMinusOneIsInvalid
{
    internal DawAppSafeHandle() : base(ownsHandle: true) { }

    protected override bool ReleaseHandle()
    {
        NativeMethods.daw_app_destroy(handle);
        return true;
    }
}

/// <summary>
/// Безопасная C#-обёртка над Rust `DawAppHandle`.
/// </summary>
public sealed class DawEngineClient : IDisposable
{
    private readonly DawAppSafeHandle _handle;

    public DawEngineClient(double sampleRate = 48_000.0)
    {
        _handle = NativeMethods.daw_app_create(sampleRate);
        if (_handle.IsInvalid)
        {
            throw new InvalidOperationException("Failed to create Rust DAW engine instance.");
        }
    }

    public void Play() => CheckStatus(NativeMethods.daw_transport_play(_handle));
    public void Stop() => CheckStatus(NativeMethods.daw_transport_stop(_handle));
    public void SetBpm(double bpm) => CheckStatus(NativeMethods.daw_transport_set_bpm(_handle, bpm));
    public void SetMasterGainDb(float gainDb) => CheckStatus(NativeMethods.daw_mixer_set_master_gain_db(_handle, gainDb));
    public ulong AddTrack(string name) => NativeMethods.daw_project_add_track(_handle, name);
    public int Undo() => NativeMethods.daw_project_undo(_handle);
    public int Redo() => NativeMethods.daw_project_redo(_handle);

    public TelemetryFrameC PollTelemetry()
    {
        CheckStatus(NativeMethods.daw_telemetry_poll(_handle, out var frame));
        return frame;
    }

    /// <summary>
    /// Демонстрация безопасной передачи массива через GC pinning (`fixed`).
    /// </summary>
    public unsafe void RenderOfflineTest(Span<float> interleavedStereo)
    {
        if (interleavedStereo.Length % 2 != 0)
        {
            throw new ArgumentException("Interleaved stereo buffer length must be even.", nameof(interleavedStereo));
        }

        fixed (float* ptr = interleavedStereo)
        {
            int status = NativeMethods.daw_engine_render_offline_test(
                _handle,
                (nuint)(interleavedStereo.Length / 2),
                ptr);
            CheckStatus(status);
        }
    }

    private static void CheckStatus(int status)
    {
        if (status != DawStatus.Ok)
        {
            throw new InvalidOperationException($"Rust FFI call failed with status code: {status}");
        }
    }

    public void Dispose() => _handle.Dispose();
}
