#nullable enable
using Microsoft.UI.Xaml;
using System;
using System.Collections.Generic;

namespace RustNativeKit;

internal sealed class RnkitExtensions : IDisposable
{
    private readonly Stack<IDisposable> active = new();
    public static IDisposable Attach(Window window)
    {
        var scope = new RnkitExtensions();
        try
        {
__INSTALL__
            return scope;
        }
        catch
        {
            scope.Dispose();
            throw;
        }
    }

    public void Dispose()
    {
        List<Exception>? errors = null;
        while (active.TryPop(out var extension))
        {
            try { extension.Dispose(); }
            catch (Exception error) { (errors ??= new()).Add(error); }
        }
        if (errors is not null) throw new AggregateException(errors);
    }
}
