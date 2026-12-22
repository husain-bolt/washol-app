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

// The single indicator uses the same font for measuring and painting.
static HFONT label_font;
static UINT label_dpi;

// The badge lives on the UI thread. Only completed drags change its preferred position.
static const WCHAR position_key[] = L"Software\\Washol";
static const WCHAR position_value[] = L"IndicatorPosition";
static POINT preferred;
static BOOL positioned;
static BOOL moving;
static RECT drag_start;

static void restore_position(void) {
    DWORD size = sizeof(preferred);
    positioned = RegGetValueW(HKEY_CURRENT_USER, position_key, position_value,
        RRF_RT_REG_BINARY, NULL, &preferred, &size) == ERROR_SUCCESS &&
        size == sizeof(preferred);
}

static POINT constrain(POINT point, RECT work, int width, int height) {
    point.x = max(work.left, min(point.x, work.right - width));
    point.y = max(work.top, min(point.y, work.bottom - height));
    return point;
}

static void finish_drag(HWND window) {
    RECT rect;
    if (!GetWindowRect(window, &rect) ||
        (rect.left == drag_start.left && rect.top == drag_start.top)) return;

    MONITORINFO monitor = {sizeof(monitor)};
    if (!GetMonitorInfoW(MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST), &monitor)) return;
    POINT origin = {rect.left, rect.top};
    preferred = constrain(origin, monitor.rcWork, rect.right - rect.left, rect.bottom - rect.top);
    positioned = TRUE;
    SetWindowPos(window, NULL, preferred.x, preferred.y, 0, 0,
        SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER);
    RegSetKeyValueW(HKEY_CURRENT_USER, position_key, position_value,
        REG_BINARY, &preferred, sizeof(preferred));
}

static int indicator_width(HWND window, const WCHAR *title, UINT dpi) {
    if (!label_font || label_dpi != dpi) {
        HFONT font = CreateFontW(-pixels(W_TYPE_LABEL, dpi),
            0, 0, 0, W_TYPE_LABEL_WEIGHT, FALSE, FALSE, FALSE, DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY,
            DEFAULT_PITCH, L"Segoe UI");
        if (!font) return 0;
        if (label_font) DeleteObject(label_font);
        label_font = font;
        label_dpi = dpi;
    }

    HDC dc = GetDC(window);
    if (!dc) return 0;
    HGDIOBJ previous = SelectObject(dc, label_font);
    SIZE size;
    BOOL measured = GetTextExtentPoint32W(dc, title, lstrlenW(title), &size);
    SelectObject(dc, previous);
    ReleaseDC(window, dc);
    return measured ? size.cx + 2 * pixels(W_INDICATOR_PADDING, dpi) : 0;
}

static LRESULT CALLBACK indicator_proc(HWND window, UINT message, WPARAM w, LPARAM l) {
    // Let Windows handle dragging, including capture, Escape and monitor transitions.
    switch (message) {
    case WM_NCHITTEST:
        return HTCAPTION;
    case WM_MOUSEACTIVATE:
        return MA_NOACTIVATE;
    case WM_SETCURSOR:
        SetCursor(LoadCursor(NULL, IDC_SIZEALL));
        return TRUE;
    case WM_ENTERSIZEMOVE:
        moving = GetWindowRect(window, &drag_start);
        return 0;
    case WM_EXITSIZEMOVE:
        if (moving) finish_drag(window);
        moving = FALSE;
        return 0;
    }
    if (message == WM_NCDESTROY && label_font) {
        DeleteObject(label_font);
        label_font = NULL;
    }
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
        HGDIOBJ previous = SelectObject(dc, label_font);
        SetBkColor(dc, color(W_INDICATOR_LIGHT));
        SetTextColor(dc, color(W_ON_INDICATOR_LIGHT));
        ExtTextOutW(dc, 0, 0, ETO_OPAQUE, &rect, NULL, 0, NULL);
        DrawTextW(dc, title, -1, &rect, DT_CENTER | DT_VCENTER | DT_SINGLELINE);
        SelectObject(dc, previous);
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

    restore_position();
    HWND window = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE |
        WS_EX_TOPMOST | WS_EX_LAYERED, cls.lpszClassName, L"", WS_POPUP,
        positioned ? preferred.x : 0, positioned ? preferred.y : 0,
        1, 1, NULL, NULL, cls.hInstance, NULL);
    if (window && !SetLayeredWindowAttributes(window, 0, 255, LWA_ALPHA)) {
        DestroyWindow(window);
        return NULL;
    }
    return window;
}

void washol_indicator(const WCHAR *title) {
    static HWND window;
    if (!IsWindow(window)) window = create_indicator();
    if (!window) return;

    SetWindowTextW(window, title);
    if (moving) {
        InvalidateRect(window, NULL, FALSE);
        return;
    }

    POINT primary = {0, 0};
    HMONITOR screen = MonitorFromPoint(positioned ? preferred : primary, MONITOR_DEFAULTTONEAREST);
    MONITORINFO monitor = {sizeof(monitor)};
    if (!GetMonitorInfoW(screen, &monitor)) return;
    RECT work = monitor.rcWork;
    UINT dpi = GetDpiForWindow(window);
    int margin = pixels(W_SPACE_2, dpi);
    int width = indicator_width(window, title, dpi);
    if (!width) return;
    int height = pixels(W_INDICATOR_HEIGHT, dpi);
    POINT bottom_right = {work.right - margin - width, work.bottom - margin - height};
    POINT origin = constrain(positioned ? preferred : bottom_right, work, width, height);
    RECT current;
    if (!GetWindowRect(window, &current)) return;
    if (current.right - current.left != width || current.bottom - current.top != height) {
        int diameter = 2 * pixels(W_RADIUS_SMALL, dpi);
        HRGN badge = CreateRoundRectRgn(0, 0, width + 1, height + 1, diameter, diameter);
        if (badge && !SetWindowRgn(window, badge, FALSE)) DeleteObject(badge);
    }
    if (current.left != origin.x || current.top != origin.y || current.right != origin.x + width ||
        current.bottom != origin.y + height || !IsWindowVisible(window)) {
        SetWindowPos(window, HWND_TOPMOST, origin.x, origin.y, width, height,
            SWP_NOACTIVATE | SWP_SHOWWINDOW);
    }
    InvalidateRect(window, NULL, FALSE);
}

int washol_location_settings(void) {
    return (INT_PTR)ShellExecuteW(NULL, L"open", L"ms-settings:privacy-location",
        NULL, NULL, SW_SHOWNORMAL) > 32;
}
