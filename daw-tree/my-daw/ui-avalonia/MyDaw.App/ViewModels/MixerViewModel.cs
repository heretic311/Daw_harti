using MyDaw.Interop;

namespace MyDaw.App.ViewModels;

public sealed class MixerViewModel
{
    private readonly DawEngineClient _engine;

    public float MasterPeakLeft { get; private set; }
    public float MasterPeakRight { get; private set; }

    public MixerViewModel(DawEngineClient engine)
    {
        _engine = engine;
    }

    public void SetMasterGainDb(float gainDb) => _engine.SetMasterGainDb(gainDb);

    public void RefreshMeters()
    {
        var frame = _engine.PollTelemetry();
        MasterPeakLeft = frame.PeakLeft;
        MasterPeakRight = frame.PeakRight;
    }
}
