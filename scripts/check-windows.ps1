param(
    [switch] $TestDrag,
    [string] $Installer
)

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
    [DllImport("user32.dll")]
    private static extern bool GetWindowRect(IntPtr window, out Rect rect);
    [DllImport("user32.dll")]
    private static extern int GetWindowLongW(IntPtr window, int index);
    [DllImport("user32.dll")]
    private static extern IntPtr SendMessageW(IntPtr window, uint message, IntPtr wParam, IntPtr lParam);
    [DllImport("user32.dll")]
    private static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int width, int height, uint flags);
    [StructLayout(LayoutKind.Sequential)]
    private struct Rect { public int Left, Top, Right, Bottom; }

    public static void CheckSize(IntPtr window) {
        uint dpi = GetDpiForWindow(window);
        int height = (int)Math.Round(20 * dpi / 96.0, MidpointRounding.AwayFromZero);
        if (dpi == 0 || !GetClientRect(window, out Rect rect) || rect.Bottom != height)
            throw new Exception("Tinggi indikator tidak sesuai dengan skala layar.");
    }

    public static void SimulateDrag(IntPtr window, int x, int y) {
        if (!GetWindowRect(window, out Rect rect)) throw new Exception("Posisi awal tidak tersedia.");
        int center = ((rect.Top + rect.Bottom) / 2 << 16) | ((rect.Left + rect.Right) / 2 & 0xffff);
        // The badge must accept pointer input and report HTCAPTION for native dragging.
        if ((GetWindowLongW(window, -20) & 0x20) != 0 ||
            SendMessageW(window, 0x0084, IntPtr.Zero, (IntPtr)center).ToInt32() != 2)
            throw new Exception("Indikator tidak menerima seretan.");

        SendMessageW(window, 0x0231, IntPtr.Zero, IntPtr.Zero); // WM_ENTERSIZEMOVE
        try {
            if (!SetWindowPos(window, IntPtr.Zero, x, y, 0, 0, 0x0015))
                throw new Exception("Gagal memindahkan indikator.");
        } finally {
            SendMessageW(window, 0x0232, IntPtr.Zero, IntPtr.Zero); // WM_EXITSIZEMOVE
        }
    }

    public static void CheckPosition(IntPtr window, int x, int y) {
        if (!GetWindowRect(window, out Rect rect) || rect.Left != x || rect.Top != y)
            throw new Exception("Posisi indikator berubah.");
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

function Wait-WasholWindow($Process) {
    $deadline = [DateTime]::UtcNow.AddSeconds(45)
    do {
        Start-Sleep -Milliseconds 250
        if ($Process.HasExited) { throw 'Washol berhenti saat dibuka.' }
        $panel = [WasholWindow]::Panel()
        $badge = [WasholWindow]::Badge()
        if ([DateTime]::UtcNow -gt $deadline) { throw 'Panel atau indikator belum muncul.' }
    } until ([WasholWindow]::IsWindowVisible($panel) -and [WasholWindow]::IsWindowVisible($badge))
    return $panel, $badge
}

$release = 'src-tauri/target/x86_64-pc-windows-msvc/release'
$appPath = "$release/Washol.exe"
if ($Installer) {
    $installerPath = (Resolve-Path -LiteralPath $Installer).Path
    $installDir = Join-Path ([System.IO.Path]::GetTempPath()) ("Washol-" + [guid]::NewGuid())
    $setup = Start-Process -FilePath $installerPath -ArgumentList "/S /D=$installDir" -Wait -PassThru
    if ($setup.ExitCode -ne 0) { throw "Installer gagal dengan kode $($setup.ExitCode)." }
    $installedApp = Join-Path $installDir 'Washol.exe'
    if (!(Test-Path -LiteralPath $installedApp -PathType Leaf)) {
        throw 'Washol.exe tidak ditemukan setelah pemasangan.'
    }
    if ((Get-FileHash -LiteralPath $installedApp).Hash -ne (Get-FileHash -LiteralPath $appPath).Hash) {
        throw 'Washol.exe yang dipasang berbeda dari hasil build.'
    }
    Write-Output "Installer berhasil memasang Washol.exe di $installDir."
    $appPath = $installedApp
}
$app = Start-Process -FilePath $appPath -PassThru
try {
    $panel, $badge = Wait-WasholWindow $app
    # WM_CLOSE mengikuti alur sembunyikan panel milik Washol.
    if (![WasholWindow]::PostMessage($panel, 0x0010, 0, 0)) { throw 'Panel gagal ditutup.' }
    Start-Sleep -Seconds 1
    $before = Get-WasholCountdown $badge
    [WasholWindow]::CheckSize($badge)
    if ($TestDrag) { [WasholWindow]::SimulateDrag($badge, 125, 150) }
    Start-Sleep -Seconds 3
    $after = Get-WasholCountdown $badge
    if ([WasholWindow]::IsWindowVisible($panel) -or $before -eq $after) {
        throw 'Hitung mundur tidak berjalan mandiri saat panel disembunyikan.'
    }
    Write-Output "$before → $after"
    if ($TestDrag) {
        [WasholWindow]::CheckPosition($badge, 125, 150)
        Stop-Process -Id $app.Id
        $app.WaitForExit()
        $app = Start-Process -FilePath $appPath -PassThru
        $panel, $badge = Wait-WasholWindow $app
        [WasholWindow]::CheckPosition($badge, 125, 150)
    }
} finally {
    if (!$app.HasExited) { Stop-Process -Id $app.Id }
}
