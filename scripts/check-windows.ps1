$ErrorActionPreference = 'Stop'

Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Text;

public static class WasholWindow {
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern IntPtr FindWindow(string className, string title);
    public static IntPtr Panel() => FindWindow(null, "Washol");
    public static IntPtr Badge() => FindWindow("WasholCountdown", null);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    public static extern int GetWindowText(IntPtr window, StringBuilder text, int capacity);
    [DllImport("user32.dll")]
    public static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")]
    private static extern uint GetDpiForWindow(IntPtr window);
    [DllImport("user32.dll")]
    private static extern bool GetClientRect(IntPtr window, out Rect rect);
    [StructLayout(LayoutKind.Sequential)]
    private struct Rect { public int Left, Top, Right, Bottom; }

    public static void CheckSize(IntPtr window) {
        uint dpi = GetDpiForWindow(window);
        int height = (int)Math.Round(20 * dpi / 96.0, MidpointRounding.AwayFromZero);
        if (dpi == 0 || !GetClientRect(window, out Rect rect) || rect.Bottom != height)
            throw new Exception("Tinggi indikator tidak sesuai dengan skala layar.");
    }

    [DllImport("user32.dll")]
    public static extern bool PostMessage(IntPtr window, uint message, IntPtr wParam, IntPtr lParam);
}
'@

function Get-WasholCountdown([IntPtr] $Window) {
    $text = [Text.StringBuilder]::new(64)
    [void][WasholWindow]::GetWindowText($Window, $text, $text.Capacity)
    if (![WasholWindow]::IsWindowVisible($Window) -or
        $text.ToString() -notmatch '^(Subuh|Zuhur|Asar|Magrib|Isya)\s+\d{2}:\d{2}:\d{2}$') {
        throw 'Indikator atau teks hitung mundur tidak ditemukan.'
    }
    return $text.ToString()
}

$release = 'src-tauri/target/x86_64-pc-windows-msvc/release'
$app = Start-Process -FilePath "$release/Washol.exe" -PassThru
try {
    $deadline = [DateTime]::UtcNow.AddSeconds(45)
    do {
        Start-Sleep -Milliseconds 250
        if ($app.HasExited) { throw 'Washol berhenti saat dibuka.' }
        $panel = [WasholWindow]::Panel()
        $badge = [WasholWindow]::Badge()
        if ([DateTime]::UtcNow -gt $deadline) { throw 'Panel atau indikator belum muncul.' }
    } until ([WasholWindow]::IsWindowVisible($panel) -and [WasholWindow]::IsWindowVisible($badge))

    # WM_CLOSE mengikuti alur sembunyikan panel milik Washol.
    if (![WasholWindow]::PostMessage($panel, 0x0010, 0, 0)) { throw 'Panel gagal ditutup.' }
    Start-Sleep -Seconds 1
    $before = Get-WasholCountdown $badge
    [WasholWindow]::CheckSize($badge)
    Start-Sleep -Seconds 3
    $after = Get-WasholCountdown $badge
    if ([WasholWindow]::IsWindowVisible($panel) -or $before -eq $after) {
        throw 'Hitung mundur tidak berjalan mandiri saat panel disembunyikan.'
    }
    Write-Output "$before → $after"
} finally {
    if (!$app.HasExited) { Stop-Process -Id $app.Id }
}
