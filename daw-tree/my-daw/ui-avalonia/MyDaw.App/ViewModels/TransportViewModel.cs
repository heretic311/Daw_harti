using MyDaw.Interop;

namespace MyDaw.App.ViewModels;

public sealed class TransportViewModel
{
    private readonly DawEngineClient _engine;

    public double Bpm { get; private set; } = 120.0;
    public bool IsPlaying { get; private set; }
    public ulong SamplePos { get; private set; }

    public TransportViewModel(DawEngineClient engine)
    {
        _engine = engine;
    }

    public void Play() => _engine.Play();
    public void Stop() => _engine.Stop();
    public void SetBpm(double bpm) => _engine.SetBpm(bpm);

    /// <summary>Вызывается по UI-таймеру (60 Гц), не блокируя DSP.</summary>
    public void RefreshFromEngine()
    {
        var frame = _engine.PollTelemetry();
        Bpm = frame.Bpm;
        IsPlaying = frame.Playing;
        SamplePos = frame.SamplePos;
    }
}
