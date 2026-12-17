using Microsoft.UI.Xaml;
using System;

namespace RnkitExample;

internal sealed class Observer : IDisposable
{
    private readonly Window window;
    private readonly string original;

    private Observer(Window root)
    {
        window = root;
        original = root.Title;
        root.Title += " · Observer";
    }

    public static IDisposable Install(Window root) => new Observer(root);
    public void Dispose() => window.Title = original;
}
