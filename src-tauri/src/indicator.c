#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <shellapi.h>
#include "tokens.h"

extern void washol_refresh_location(void);

static int pixels(int logical, UINT dpi) {
    return MulDiv(logical, dpi, 96);
}

static COLORREF color(unsigned rgb) {
    return RGB(rgb >> 16, rgb >> 8, rgb);
}

static LRESULT CALLBACK indicator_proc(HWND window, UINT message, WPARAM w, LPARAM l) {
    if (message == WM_TIMECHANGE ||
        (message == WM_POWERBROADCAST && w == PBT_APMRESUMEAUTOMATIC)) {
        washol_refresh_location();
    }
    if (message == WM_PAINT) {
        PAINTSTRUCT paint;
        RECT rect;
        WCHAR title[64];
        HDC dc = BeginPaint(window, &paint);
        GetClientRect(window, &rect);
        GetWindowTextW(window, title, ARRAYSIZE(title));
        HFONT font = CreateFontW(-pixels(W_TYPE_BODY, GetDpiForWindow(window)),
            0, 0, 0, W_TYPE_LABEL_WEIGHT, FALSE, FALSE, FALSE, DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY,
            DEFAULT_PITCH, L"Segoe UI");
        HGDIOBJ previous = SelectObject(dc, font);
        SetBkColor(dc, color(W_INDICATOR_LIGHT));
        SetTextColor(dc, color(W_ON_INDICATOR_LIGHT));
        ExtTextOutW(dc, 0, 0, ETO_OPAQUE, &rect, NULL, 0, NULL);
        DrawTextW(dc, title, -1, &rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        SelectObject(dc, previous);
        DeleteObject(font);
        EndPaint(window, &paint);
        return 0;
    }
    return DefWindowProcW(window, message, w, l);
}

// Owned by the application's UI thread, independent of the panel's visibility.
static HWND create_indicator(void) {
    WNDCLASSW cls = {0};
    cls.hInstance = GetModuleHandleW(NULL);
    cls.lpszClassName = L"WasholCountdown";
    cls.lpfnWndProc = indicator_proc;
    if (!RegisterClassW(&cls) && GetLastError() != ERROR_CLASS_ALREADY_EXISTS) return NULL;

    HWND window = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE |
        WS_EX_TOPMOST | WS_EX_LAYERED | WS_EX_TRANSPARENT,
        cls.lpszClassName, L"", WS_POPUP, 0, 0, 1, 1, NULL, NULL, cls.hInstance, NULL);
    if (window && !SetLayeredWindowAttributes(window, 0, 255, LWA_ALPHA)) {
        DestroyWindow(window);
        return NULL;
    }
    return window;
}

void washol_indicator(const WCHAR *title) {
    static HWND window;
    RECT work, current;
    if (!SystemParametersInfoW(SPI_GETWORKAREA, 0, &work, 0)) return;
    if (!IsWindow(window)) window = create_indicator();
    if (!window) return;

    UINT dpi = GetDpiForWindow(window);
    int margin = pixels(W_SPACE_2, dpi);
    int width = pixels(148, dpi);
    int height = pixels(W_CONTROL_HEIGHT, dpi);
    int left = work.right - margin - width;
    int top = work.bottom - margin - height;
    GetWindowRect(window, &current);
    if (current.right - current.left != width || current.bottom - current.top != height) {
        HRGN pill = CreateRoundRectRgn(0, 0, width + 1, height + 1, height, height);
        if (pill && !SetWindowRgn(window, pill, FALSE)) DeleteObject(pill);
    }
    SetWindowTextW(window, title);
    if (current.left != left || current.top != top || current.right != left + width ||
        current.bottom != top + height || !IsWindowVisible(window)) {
        SetWindowPos(window, HWND_TOPMOST, left, top, width, height,
            SWP_NOACTIVATE | SWP_SHOWWINDOW);
    }
    InvalidateRect(window, NULL, FALSE);
}

int washol_location_settings(void) {
    return (INT_PTR)ShellExecuteW(NULL, L"open", L"ms-settings:privacy-location",
        NULL, NULL, SW_SHOWNORMAL) > 32;
}
