using MyDaw.Interop;

namespace MyDaw.App.ViewModels;

public sealed class MainWindowViewModel
{
    public TransportViewModel Transport { get; }
    public MixerViewModel Mixer { get; }

    public MainWindowViewModel(DawEngineClient engine)
    {
        Transport = new TransportViewModel(engine);
        Mixer = new MixerViewModel(engine);
    }
}
