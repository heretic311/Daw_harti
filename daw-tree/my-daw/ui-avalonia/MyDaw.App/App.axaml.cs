using Avalonia;
using Avalonia.Controls.ApplicationLifetimes;
using Avalonia.Markup.Xaml;
using MyDaw.App.ViewModels;
using MyDaw.App.Views;
using MyDaw.Interop;

namespace MyDaw.App;

public partial class App : Application
{
    private DawEngineClient? _engine;

    public override void Initialize() => AvaloniaXamlLoader.Load(this);

    public override void OnFrameworkInitializationCompleted()
    {
        if (ApplicationLifetime is IClassicDesktopStyleApplicationLifetime desktop)
        {
            _engine = new DawEngineClient(48_000.0);
            desktop.MainWindow = new MainWindow
            {
                DataContext = new MainWindowViewModel(_engine)
            };
            desktop.Exit += (_, _) => _engine?.Dispose();
        }

        base.OnFrameworkInitializationCompleted();
    }
}
