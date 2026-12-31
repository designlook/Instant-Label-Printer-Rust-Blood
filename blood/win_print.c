#define WIN32_LEAN_AND_MEAN
#define UNICODE
#define _UNICODE
#include <windows.h>
#include <winspool.h>
#include <shellapi.h>
#include <commdlg.h>
#include <wctype.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <math.h>

typedef struct { uint32_t version; void *callback; int32_t suppress_bg; int32_t suppress_codecs; } GpStartupInput;
typedef struct { int x, y, w, h; } GpRectI;
typedef struct { uint32_t width, height; int32_t stride; uint32_t format; void *scan0; uintptr_t reserved; } GpBitmapData;

__declspec(dllimport) int32_t __stdcall GdiplusStartup(uintptr_t *token, const GpStartupInput *input, void *output);
__declspec(dllimport) int32_t __stdcall GdipCreateBitmapFromFile(const wchar_t *path, void **bitmap);
__declspec(dllimport) int32_t __stdcall GdipCreateBitmapFromScan0(int w, int h, int stride, uint32_t format, void *scan0, void **bitmap);
__declspec(dllimport) int32_t __stdcall GdipGetImageWidth(void *image, uint32_t *w);
__declspec(dllimport) int32_t __stdcall GdipGetImageHeight(void *image, uint32_t *h);
__declspec(dllimport) int32_t __stdcall GdipGetImageGraphicsContext(void *image, void **graphics);
__declspec(dllimport) int32_t __stdcall GdipSetInterpolationMode(void *graphics, int mode);
__declspec(dllimport) int32_t __stdcall GdipDrawImageRectI(void *graphics, void *image, int x, int y, int w, int h);
__declspec(dllimport) int32_t __stdcall GdipDeleteGraphics(void *graphics);
__declspec(dllimport) int32_t __stdcall GdipBitmapLockBits(void *bitmap, const void *rect, uint32_t flags, uint32_t format, void *locked);
__declspec(dllimport) int32_t __stdcall GdipBitmapUnlockBits(void *bitmap, void *locked);
__declspec(dllimport) int32_t __stdcall GdipCreateHBITMAPFromBitmap(void *bitmap, HBITMAP *hbm, uint32_t background);
__declspec(dllimport) int32_t __stdcall GdipDisposeImage(void *image);

static size_t utf16_to_utf8(const wchar_t *w, char *out, size_t cap);
static int to_wide(const char *s, wchar_t *out, int cap);

static int gdip_ready = 0;
static void ensure_gdip(void) {
    if (gdip_ready) return;
    GpStartupInput in;
    in.version = 1u;
    in.callback = NULL;
    in.suppress_bg = 0;
    in.suppress_codecs = 0;
    uintptr_t token = 0;
    if (GdiplusStartup(&token, &in, NULL) == 0) gdip_ready = 1;
}

static void *load_scaled_bitmap(const char *path, int max_side, uint32_t *out_w, uint32_t *out_h) {
    ensure_gdip();
    if (!gdip_ready || !path || !*path) return NULL;
    wchar_t wp[2048];
    if (!to_wide(path, wp, 2048)) return NULL;
    void *src = NULL;
    if (GdipCreateBitmapFromFile(wp, &src) != 0 || !src) return NULL;
    uint32_t iw = 0, ih = 0;
    GdipGetImageWidth(src, &iw);
    GdipGetImageHeight(src, &ih);
    if (iw == 0 || ih == 0) { GdipDisposeImage(src); return NULL; }
    uint32_t tw = iw, th = ih;
    if (max_side > 0) {
        uint32_t longest = iw > ih ? iw : ih;
        if (longest > (uint32_t)max_side) {
            double s = (double)max_side / (double)longest;
            tw = (uint32_t)llround((double)iw * s); if (tw == 0) tw = 1;
            th = (uint32_t)llround((double)ih * s); if (th == 0) th = 1;
        }
    }
    if (tw == iw && th == ih) {
        if (out_w) *out_w = tw;
        if (out_h) *out_h = th;
        return src;
    }
    void *dst = NULL;
    if (GdipCreateBitmapFromScan0((int)tw, (int)th, 0, 0x0026200Au, NULL, &dst) != 0 || !dst) {
        GdipDisposeImage(src);
        return NULL;
    }
    void *g = NULL;
    if (GdipGetImageGraphicsContext(dst, &g) != 0 || !g) {
        GdipDisposeImage(dst);
        GdipDisposeImage(src);
        return NULL;
    }
    GdipSetInterpolationMode(g, 7);
    GdipDrawImageRectI(g, src, 0, 0, (int)tw, (int)th);
    GdipDeleteGraphics(g);
    GdipDisposeImage(src);
    if (out_w) *out_w = tw;
    if (out_h) *out_h = th;
    return dst;
}

int32_t blood_win_pick_image(uint8_t *out, size_t cap) {
    if (!out || cap == 0) return 0;
    wchar_t file[1024];
    file[0] = 0;
    OPENFILENAMEW ofn;
    memset(&ofn, 0, sizeof(ofn));
    ofn.lStructSize = sizeof(ofn);
    ofn.hwndOwner = GetActiveWindow();
    ofn.lpstrFilter = L"Images (*.png;*.jpg;*.jpeg;*.gif)\0*.png;*.jpg;*.jpeg;*.gif\0All files (*.*)\0*.*\0\0";
    ofn.nFilterIndex = 1;
    ofn.lpstrFile = file;
    ofn.nMaxFile = 1024;
    ofn.lpstrTitle = L"Choose image";
    ofn.lpstrDefExt = L"png";
    ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER;
    if (!GetOpenFileNameW(&ofn)) return 0;
    char tmp[2048];
    size_t n = utf16_to_utf8(file, tmp, sizeof(tmp));
    if (n == 0 || n >= cap) return -1;
    memcpy(out, tmp, n);
    return (int32_t)n;
}

int32_t blood_win_image_info(const uint8_t *path, size_t len, double *out2) {
    if (!path || len == 0 || len > 2047 || !out2) return -1;
    char p[2048];
    memcpy(p, path, len);
    p[len] = 0;
    uint32_t w = 0, h = 0;
    void *img = load_scaled_bitmap(p, 512, &w, &h);
    if (!img) return -1;
    GdipDisposeImage(img);
    out2[0] = (double)w;
    out2[1] = (double)h;
    return 0;
}

int32_t blood_win_image_rgba(const uint8_t *path, size_t len, uint8_t *out, size_t cap, uint64_t w, uint64_t h) {
    if (!path || len == 0 || len > 2047 || !out || w == 0 || h == 0) return -1;
    if (w > 2048 || h > 2048 || cap < (size_t)(w * h * 4u)) return -1;
    char p[2048];
    memcpy(p, path, len);
    p[len] = 0;
    uint32_t tw = 0, th = 0;
    void *img = load_scaled_bitmap(p, 512, &tw, &th);
    if (!img) return -1;
    if ((uint64_t)tw != w || (uint64_t)th != h) { GdipDisposeImage(img); return -1; }
    GpRectI r;
    r.x = 0; r.y = 0; r.w = (int)tw; r.h = (int)th;
    GpBitmapData bd;
    memset(&bd, 0, sizeof(bd));
    if (GdipBitmapLockBits(img, &r, 1u, 0x0026200Au, &bd) != 0) {
        GdipDisposeImage(img);
        return -1;
    }
    const uint8_t *src = (const uint8_t *)bd.scan0;
    for (uint32_t y = 0; y < th; ++y) {
        const uint8_t *s = src + (size_t)y * (size_t)bd.stride;
        uint8_t *d = out + (size_t)y * (size_t)tw * 4u;
        for (uint32_t x = 0; x < tw; ++x) {
            d[x * 4u + 0u] = s[x * 4u + 2u];
            d[x * 4u + 1u] = s[x * 4u + 1u];
            d[x * 4u + 2u] = s[x * 4u + 0u];
            d[x * 4u + 3u] = s[x * 4u + 3u];
        }
    }
    GdipBitmapUnlockBits(img, &bd);
    GdipDisposeImage(img);
    return 0;
}

static int draw_image_file(HDC dc, const char *path, double x, double y, double w, int width, int height) {
    uint32_t iw = 0, ih = 0;
    void *img = load_scaled_bitmap(path, 0, &iw, &ih);
    if (!img) return 0;
    HBITMAP hbm = NULL;
    if (GdipCreateHBITMAPFromBitmap(img, &hbm, 0xFFFFFFFFu) != 0 || !hbm) {
        GdipDisposeImage(img);
        return 0;
    }
    HDC mdc = CreateCompatibleDC(NULL);
    if (!mdc) { DeleteObject(hbm); GdipDisposeImage(img); return 0; }
    HGDIOBJ old = SelectObject(mdc, hbm);
    int dw = (int)llround((double)width * w);
    if (dw < 1) dw = 1;
    int dh = (int)llround((double)dw * (double)ih / (double)iw);
    if (dh < 1) dh = 1;
    int px = (int)llround((double)width * x);
    int py = (int)llround((double)height * y);
    SetStretchBltMode(dc, 4);
    int ok = StretchBlt(dc, px, py, dw, dh, mdc, 0, 0, (int)iw, (int)ih, SRCCOPY) != 0;
    SelectObject(mdc, old);
    DeleteDC(mdc);
    DeleteObject(hbm);
    GdipDisposeImage(img);
    return ok;
}

static int wcs_icontains(const wchar_t *hay, const wchar_t *needle) {
    if (!hay || !needle || !*needle) return 0;
    size_t nl = wcslen(needle);
    for (const wchar_t *p = hay; *p; ++p) {
        size_t i = 0;
        while (i < nl && p[i] && towlower((wint_t)p[i]) == towlower((wint_t)needle[i])) ++i;
        if (i == nl) return 1;
    }
    return 0;
}

static size_t utf16_to_utf8(const wchar_t *w, char *out, size_t cap) {
    if (!w || !out || cap == 0) return 0;
    int n = WideCharToMultiByte(CP_UTF8, 0, w, -1, out, (int)cap, NULL, NULL);
    if (n <= 0) { out[0] = 0; return 0; }
    return (size_t)(n - 1);
}

static int to_wide(const char *s, wchar_t *out, int cap) {
    if (!s || !out || cap <= 0) return 0;
    int n = MultiByteToWideChar(CP_UTF8, 0, s, -1, out, cap);
    if (n <= 0) { out[0] = 0; return 0; }
    return 1;
}

static char *next_line(char **p, size_t *rem) {
    if (*rem == 0) return NULL;
    char *line = *p;
    char *nl = (char *)memchr(line, '\n', *rem);
    if (nl) {
        *nl = 0;
        size_t consumed = (size_t)(nl - line) + 1;
        *p = nl + 1;
        *rem -= consumed;
    } else {
        *p += *rem;
        *rem = 0;
    }
    return line;
}

static double parse_d(char *s) { return s ? strtod(s, NULL) : 0.0; }
static int parse_i(char *s) { return s ? (int)llround(strtod(s, NULL)) : 0; }

uint64_t blood_win_list_printers(uint8_t *out, size_t cap) {
    if (!out || cap == 0) return 0;
    out[0] = 0;
    DWORD needed = 0, returned = 0;
    EnumPrintersW(PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS, NULL, 4, NULL, 0, &needed, &returned);
    if (needed == 0) return 0;
    BYTE *buf = (BYTE *)malloc(needed);
    if (!buf) return 0;
    if (!EnumPrintersW(PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS, NULL, 4, buf, needed, &needed, &returned)) {
        free(buf);
        return 0;
    }
    PRINTER_INFO_4W *info = (PRINTER_INFO_4W *)buf;
    wchar_t def[512];
    DWORD def_n = 512;
    def[0] = 0;
    GetDefaultPrinterW(def, &def_n);
    DWORD pref = (DWORD)-1;
    for (DWORD i = 0; i < returned; ++i) {
        if (info[i].pPrinterName && def[0] && wcscmp(info[i].pPrinterName, def) == 0) { pref = i; break; }
    }
    for (DWORD i = 0; i < returned; ++i) {
        if (info[i].pPrinterName && wcs_icontains(info[i].pPrinterName, L"DYMO")) { pref = i; break; }
    }
    if (pref == (DWORD)-1 && returned > 0) pref = 0;
    size_t used = 0;
    char name[1024];
    DWORD total = returned + (pref == (DWORD)-1 ? 0u : 1u);
    for (DWORD pass = 0; pass < total; ++pass) {
        DWORD i;
        if (pref == (DWORD)-1) i = pass;
        else if (pass == 0) i = pref;
        else i = pass - 1 < pref ? pass - 1 : pass;
        if (i >= returned) continue;
        if (!info[i].pPrinterName || !*info[i].pPrinterName) continue;
        size_t n = utf16_to_utf8(info[i].pPrinterName, name, sizeof(name));
        if (n == 0) continue;
        if (used + n + 1 >= cap) break;
        memcpy(out + used, name, n);
        used += n;
        out[used++] = '\n';
    }
    out[used] = 0;
    free(buf);
    return (uint64_t)used;
}

uint64_t blood_win_list_papers(const uint8_t *name, size_t nlen, uint8_t *out, size_t cap) {
    if (!name || nlen == 0 || nlen > 1023 || !out || cap == 0) return 0;
    out[0] = 0;
    char printer[1024];
    memcpy(printer, name, nlen);
    printer[nlen] = 0;
    wchar_t wname[1024];
    if (!to_wide(printer, wname, 1024) || !wname[0]) return 0;
    int np = DeviceCapabilitiesW(wname, NULL, DC_PAPERS, NULL, NULL);
    if (np <= 0 || np > 8192) return 0;
    WORD *ids = (WORD *)calloc((size_t)np, sizeof(WORD));
    POINT *dims = (POINT *)calloc((size_t)np, sizeof(POINT));
    wchar_t *names = (wchar_t *)calloc((size_t)np, 64 * sizeof(wchar_t));
    if (!ids || !dims || !names) { free(ids); free(dims); free(names); return 0; }
    int got = 0;
    if (DeviceCapabilitiesW(wname, NULL, DC_PAPERS, (LPWSTR)ids, NULL) == np &&
        DeviceCapabilitiesW(wname, NULL, DC_PAPERSIZE, (LPWSTR)dims, NULL) == np &&
        DeviceCapabilitiesW(wname, NULL, DC_PAPERNAMES, (LPWSTR)names, NULL) == np) {
        size_t used = 0;
        for (int i = 0; i < np; ++i) {
            const wchar_t *pn = names + (size_t)i * 64;
            if (!pn[0]) continue;
            double w_in = (double)dims[i].x / 254.0;
            double h_in = (double)dims[i].y / 254.0;
            if (w_in < 0.2 || h_in < 0.2 || w_in > 40.0 || h_in > 40.0) continue;
            char name_utf8[512];
            utf16_to_utf8(pn, name_utf8, sizeof(name_utf8));
            for (char *q = name_utf8; *q; ++q) { if (*q == '\t' || *q == '\n' || *q == '\r') *q = ' '; }
            char line[700];
            int n = snprintf(line, sizeof(line), "%.3f\t%.3f\t%s\n", w_in, h_in, name_utf8);
            if (n <= 0) continue;
            if (used + (size_t)n + 1 > cap) break;
            memcpy(out + used, line, (size_t)n);
            used += (size_t)n;
            got++;
        }
        out[used] = 0;
    }
    free(ids); free(dims); free(names);
    return (uint64_t)strlen((char *)out);
}

typedef struct {
    char *buf;
    size_t cap;
    size_t used;
} FontSink;

static int CALLBACK font_enum_cb(const LOGFONTW *lf, const TEXTMETRICW *tm, DWORD type, LPARAM lp) {
    (void)tm; (void)type;
    FontSink *sink = (FontSink *)lp;
    if (!lf || lf->lfFaceName[0] == 0 || lf->lfFaceName[0] == L'@') return 1;
    char name[256];
    size_t n = utf16_to_utf8(lf->lfFaceName, name, sizeof(name));
    if (n == 0) return 1;
    size_t old_len = sink->used;
    if (old_len > 0) {
        if (strstr(sink->buf, name) != NULL) {
            char needle[260];
            snprintf(needle, sizeof(needle), "\n%s\n", name);
            if (strstr(sink->buf, needle) != NULL) return 1;
        }
    }
    if (sink->used + n + 2 > sink->cap) return 0;
    memcpy(sink->buf + sink->used, name, n);
    sink->used += n;
    sink->buf[sink->used++] = '\n';
    sink->buf[sink->used] = 0;
    return 1;
}

uint64_t blood_win_list_fonts(uint8_t *out, size_t cap) {
    if (!out || cap < 16) return 0;
    out[0] = 0;
    FontSink sink = { (char *)out, cap, 0 };
    HDC dc = GetDC(NULL);
    if (!dc) return 0;
    LOGFONTW lf;
    memset(&lf, 0, sizeof(lf));
    lf.lfCharSet = DEFAULT_CHARSET;
    EnumFontFamiliesExW(dc, &lf, font_enum_cb, (LPARAM)&sink, 0);
    ReleaseDC(NULL, dc);
    return (uint64_t)sink.used;
}

static int prepare_mode(HANDLE hPrinter, const wchar_t *wname, double w_in, double h_in, int orient, DEVMODEW *dm) {
    int np = DeviceCapabilitiesW(wname, NULL, DC_PAPERS, NULL, NULL);
    if (np > 0 && np < 4096) {
        WORD *ids = (WORD *)calloc((size_t)np, sizeof(WORD));
        POINT *dims = (POINT *)calloc((size_t)np, sizeof(POINT));
        wchar_t *names = (wchar_t *)calloc((size_t)np, 64 * sizeof(wchar_t));
        if (ids && dims && names &&
            DeviceCapabilitiesW(wname, NULL, DC_PAPERS, (LPWSTR)ids, NULL) == np &&
            DeviceCapabilitiesW(wname, NULL, DC_PAPERSIZE, (LPWSTR)dims, NULL) == np &&
            DeviceCapabilitiesW(wname, NULL, DC_PAPERNAMES, (LPWSTR)names, NULL) == np) {
            double t0 = (w_in < h_in ? w_in : h_in) * 254.0;
            double t1 = (w_in < h_in ? h_in : w_in) * 254.0;
            double best = 1e18;
            int besti = -1;
            for (int i = 0; i < np; ++i) {
                double dw = dims[i].x < dims[i].y ? dims[i].x : dims[i].y;
                double dh = dims[i].x < dims[i].y ? dims[i].y : dims[i].x;
                double diff = fabs(dw - t0) + fabs(dh - t1);
                if (diff < best) { best = diff; besti = i; }
            }
            if (besti >= 0 && best < 80.0) {
                dm->dmFields |= DM_PAPERSIZE | DM_FORMNAME;
                dm->dmPaperSize = (short)ids[besti];
                const wchar_t *pn = names + (size_t)besti * 64;
                wcsncpy(dm->dmFormName, pn, CCHFORMNAME - 1);
                dm->dmFormName[CCHFORMNAME - 1] = 0;
            }
        }
        free(ids); free(dims); free(names);
    }
    dm->dmFields |= DM_ORIENTATION | DM_COLOR | DM_COPIES;
    dm->dmOrientation = orient ? DMORIENT_LANDSCAPE : DMORIENT_PORTRAIT;
    dm->dmColor = DMCOLOR_MONOCHROME;
    dm->dmCopies = 1;
    if (DocumentPropertiesW(NULL, hPrinter, (LPWSTR)wname, dm, dm, DM_IN_BUFFER | DM_OUT_BUFFER) != IDOK) return 0;
    return 1;
}

static int open_printer_dc(const char *printer_utf8, double w_in, double h_in, int orient,
                           HDC *out_dc, DEVMODEW **out_dm, wchar_t **out_wname) {
    *out_dc = NULL; *out_dm = NULL; *out_wname = NULL;
    wchar_t wname[1024];
    if (!to_wide(printer_utf8, wname, 1024) || !wname[0]) return -1;
    HANDLE hPrinter = NULL;
    if (!OpenPrinterW(wname, &hPrinter, NULL)) return -3;
    LONG dmsize = DocumentPropertiesW(NULL, hPrinter, wname, NULL, NULL, 0);
    if (dmsize <= 0) { ClosePrinter(hPrinter); return -4; }
    DEVMODEW *dm = (DEVMODEW *)calloc(1, (size_t)dmsize);
    if (!dm) { ClosePrinter(hPrinter); return -4; }
    if (DocumentPropertiesW(NULL, hPrinter, wname, dm, NULL, DM_OUT_BUFFER) != IDOK ||
        !prepare_mode(hPrinter, wname, w_in, h_in, orient, dm)) {
        free(dm); ClosePrinter(hPrinter); return -4;
    }
    HDC dc = CreateDCW(L"WINSPOOL", wname, NULL, dm);
    ClosePrinter(hPrinter);
    if (!dc) { free(dm); return -5; }
    wchar_t *copy_name = (wchar_t *)malloc(sizeof(wname));
    if (!copy_name) { DeleteDC(dc); free(dm); return -4; }
    memcpy(copy_name, wname, sizeof(wname));
    *out_dc = dc; *out_dm = dm; *out_wname = copy_name;
    return 0;
}

int32_t blood_win_printer_metrics(const uint8_t *name, size_t nlen, double w_in, double h_in,
                                  int32_t orient, double *out, size_t out_count) {
    if (!name || nlen == 0 || nlen > 1023 || !out || out_count < 8) return -1;
    char printer[1024];
    memcpy(printer, name, nlen);
    printer[nlen] = 0;
    HDC dc = NULL;
    DEVMODEW *dm = NULL;
    wchar_t *wn = NULL;
    int rc = open_printer_dc(printer, w_in, h_in, orient, &dc, &dm, &wn);
    if (rc != 0) return rc;
    int pw = GetDeviceCaps(dc, PHYSICALWIDTH);
    int ph = GetDeviceCaps(dc, PHYSICALHEIGHT);
    int ox = GetDeviceCaps(dc, PHYSICALOFFSETX);
    int oy = GetDeviceCaps(dc, PHYSICALOFFSETY);
    int w = GetDeviceCaps(dc, HORZRES);
    int h = GetDeviceCaps(dc, VERTRES);
    int dx = GetDeviceCaps(dc, LOGPIXELSX);
    int dy = GetDeviceCaps(dc, LOGPIXELSY);
    DeleteDC(dc);
    free(dm);
    free(wn);
    if (dx <= 0 || dy <= 0) return -5;
    out[0] = (double)pw; out[1] = (double)ph;
    out[2] = (double)ox; out[3] = (double)oy;
    out[4] = (double)w;  out[5] = (double)h;
    out[6] = (double)dx; out[7] = (double)dy;
    return 0;
}

static int line_width_px(HDC dc, const char *utf8, int *out_w, int *out_h) {
    wchar_t wbuf[4096];
    if (!to_wide(utf8 ? utf8 : "", wbuf, 4096)) { *out_w = 0; *out_h = 0; return 0; }
    SIZE sz;
    if (!GetTextExtentPoint32W(dc, wbuf, (int)wcslen(wbuf), &sz)) { *out_w = 0; *out_h = 0; return 0; }
    *out_w = (int)sz.cx;
    *out_h = (int)sz.cy;
    return 1;
}

static int section_font(HDC dc, const char *family_utf8, int bold, double pt, int dy) {
    wchar_t fam[LF_FACESIZE];
    if (!to_wide(family_utf8 ? family_utf8 : "", fam, LF_FACESIZE) || !fam[0]) {
        wcsncpy(fam, L"Segoe UI", LF_FACESIZE - 1);
        fam[LF_FACESIZE - 1] = 0;
    }
    int weight = bold ? 700 : 400;
    int fh = -(int)llround(pt * dy / 72.0);
    if (fh > -1) fh = -1;
    HFONT font = CreateFontW(fh, 0, 0, 0, weight, 0, 0, 0, DEFAULT_CHARSET,
                             OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, NONANTIALIASED_QUALITY,
                             DEFAULT_PITCH | FF_DONTCARE, fam);
    if (!font) return 0;
    SelectObject(dc, font);
    return 1;
}

static int draw_section(HDC dc, char **lines, int line_count, int qr_size, char **qr_rows, const char *font_name, int bold, double pt,
                        int border_on, double padding_in, double border_pt, int valign, int align,
                        int x0, int y0, int x1, int y1, int dx, int dy) {
    int gapx = (int)llround(3.0 * dx / 72.0);
    int gapy = (int)llround(3.0 * dy / 72.0);
    int sx0 = x0 + gapx, sy0 = y0 + gapy, sx1 = x1 - gapx, sy1 = y1 - gapy;
    if (sx1 <= sx0 + 2 || sy1 <= sy0 + 2) return 1;
    int penw0 = border_on ? (int)llround(border_pt * dy / 72.0) : 0;
    if (border_on && penw0 < 1) penw0 = 1;
    int padx0 = border_on ? (int)llround(padding_in * dx) + penw0 : 0;
    int pady0 = border_on ? (int)llround(padding_in * dy) + penw0 : 0;
    if (qr_size > 0) {
        int avail_w = sx1 - sx0 - 2 * padx0;
        int avail_h = sy1 - sy0 - 2 * pady0;
        if (avail_w <= 0 || avail_h <= 0) return 1;
        int total = qr_size + 8;
        int avail_side = avail_w < avail_h ? avail_w : avail_h;
        if (avail_side < total) return 1;
        int side = avail_side;
        int target = (int)llround(pt * 3.0 * dy / 72.0);
        if (target < side) side = target;
        int module = side / total;
        if (module < 1) module = 1;
        int drawn = module * total;
        int content_w = drawn + 2 * padx0;
        int content_h = drawn + 2 * pady0;
        int cx = align == 0 ? sx0 : align == 2 ? sx1 - content_w : sx0 + (sx1 - sx0 - content_w) / 2;
        int cy = valign == 0 ? sy0 : valign == 2 ? sy1 - content_h : sy0 + (sy1 - sy0 - content_h) / 2;
        if (cx < sx0) cx = sx0;
        if (cy < sy0) cy = sy0;
        if (border_on) {
            HPEN pen = CreatePen(PS_SOLID, penw0, RGB(0, 0, 0));
            HGDIOBJ oldpen = SelectObject(dc, pen);
            HGDIOBJ oldbrush = SelectObject(dc, GetStockObject(NULL_BRUSH));
            Rectangle(dc, cx, cy, cx + content_w, cy + content_h);
            SelectObject(dc, oldbrush);
            SelectObject(dc, oldpen);
            DeleteObject(pen);
        }
        HBRUSH br = CreateSolidBrush(RGB(0, 0, 0));
        HGDIOBJ oldbr = SelectObject(dc, br);
        int qx = cx + padx0, qy = cy + pady0;
        for (int r = 0; r < qr_size; ++r) {
            const char *row = qr_rows[r];
            if (!row) continue;
            for (int c = 0; c < qr_size; ++c) {
                if (row[c] != '1') continue;
                RECT rr;
                rr.left = qx + (c + 4) * module;
                rr.top = qy + (r + 4) * module;
                rr.right = rr.left + module;
                rr.bottom = rr.top + module;
                FillRect(dc, &rr, br);
            }
        }
        SelectObject(dc, oldbr);
        DeleteObject(br);
        return 1;
    }
    if (line_count <= 0) return 1;
    if (!section_font(dc, font_name, bold, pt, dy)) return 0;
    int line_h = (int)llround(pt * dy / 72.0 * 1.4);
    if (line_h < 1) line_h = 1;
    int block_w = 0;
    int extra_h = 0;
    for (int i = 0; i < line_count; ++i) {
        int lw = 0, lh = 0;
        line_width_px(dc, lines[i], &lw, &lh);
        if (lw > block_w) block_w = lw;
        if (lh > extra_h) extra_h = lh;
    }
    if (block_w < 1) block_w = 1;
    int block_h = line_h * line_count;
    int penw = border_on ? (int)llround(border_pt * dy / 72.0) : 0;
    if (border_on && penw < 1) penw = 1;
    int padx = border_on ? (int)llround(padding_in * dx) + penw : 0;
    int pady = border_on ? (int)llround(padding_in * dy) + penw : 0;
    int content_w = block_w + 2 * padx;
    int content_h = block_h + 2 * pady;
    int cx = align == 0 ? sx0 : align == 2 ? sx1 - content_w : sx0 + (sx1 - sx0 - content_w) / 2;
    int cy = valign == 0 ? sy0 : valign == 2 ? sy1 - content_h : sy0 + (sy1 - sy0 - content_h) / 2;
    if (cx < sx0) cx = sx0;
    if (cy < sy0) cy = sy0;
    if (border_on) {
        HPEN pen = CreatePen(PS_SOLID, penw, RGB(0, 0, 0));
        HGDIOBJ oldpen = SelectObject(dc, pen);
        HGDIOBJ oldbrush = SelectObject(dc, GetStockObject(NULL_BRUSH));
        Rectangle(dc, cx, cy, cx + content_w, cy + content_h);
        SelectObject(dc, oldbrush);
        SelectObject(dc, oldpen);
        DeleteObject(pen);
    }
    UINT align_flag = align == 1 ? DT_CENTER : align == 2 ? DT_RIGHT : DT_LEFT;
    UINT flags = align_flag | DT_SINGLELINE | DT_TOP | DT_NOPREFIX;
    int ok = 1;
    for (int i = 0; i < line_count; ++i) {
        wchar_t wbuf[4096];
        if (!to_wide(lines[i], wbuf, 4096)) continue;
        int ty = cy + pady + i * line_h;
        RECT tr = { cx + padx, ty, cx + padx + block_w, ty + line_h };
        if (DrawTextW(dc, wbuf, -1, &tr, flags) <= 0) ok = 0;
    }
    return ok;
}

typedef struct {
    int done;
    int ok;
    HWND edit;
} NativeEditDlg;

static NativeEditDlg *g_native_edit = NULL;

static LRESULT CALLBACK native_edit_proc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    NativeEditDlg *d = (NativeEditDlg *)GetWindowLongPtrW(hwnd, GWLP_USERDATA);
    switch (msg) {
    case WM_NCCREATE: {
        CREATESTRUCTW *cs = (CREATESTRUCTW *)lp;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, (LONG_PTR)cs->lpCreateParams);
        return TRUE;
    }
    case WM_COMMAND: {
        int id = LOWORD(wp);
        if (id == IDOK) {
            if (d) { d->done = 1; d->ok = 1; }
            return 0;
        }
        if (id == IDCANCEL) {
            if (d) { d->done = 1; d->ok = 0; }
            return 0;
        }
        break;
    }
    case WM_CLOSE:
        if (d) { d->done = 1; d->ok = 0; }
        return 0;
    }
    return DefWindowProcW(hwnd, msg, wp, lp);
}

typedef struct {
    DWORD pid;
    HWND found;
} OwnerSearch;

static BOOL CALLBACK find_owner_cb(HWND hwnd, LPARAM lp) {
    OwnerSearch *s = (OwnerSearch *)lp;
    DWORD pid = 0;
    GetWindowThreadProcessId(hwnd, &pid);
    if (pid == s->pid && IsWindowVisible(hwnd) && GetWindow(hwnd, GW_OWNER) == NULL) {
        s->found = hwnd;
        return FALSE;
    }
    return TRUE;
}

int32_t blood_win_edit_text(const uint8_t *title, size_t tlen,
                            const uint8_t *initial, size_t ilen,
                            uint8_t *out, size_t cap) {
    if (!out || cap == 0) return -1;
    out[0] = 0;
    char *title_s = (char *)malloc(tlen + 1);
    char *init_s = (char *)malloc(ilen + 1);
    if (!title_s || !init_s) { free(title_s); free(init_s); return -1; }
    memcpy(title_s, title ? title : (const uint8_t *)"", tlen);
    title_s[tlen] = 0;
    memcpy(init_s, initial ? initial : (const uint8_t *)"", ilen);
    init_s[ilen] = 0;
    wchar_t wtitle[256];
    if (!to_wide(title_s, wtitle, 256)) wcscpy(wtitle, L"Edit text");
    int wlen = MultiByteToWideChar(CP_UTF8, 0, init_s, -1, NULL, 0);
    wchar_t *winit = (wchar_t *)malloc((size_t)(wlen > 0 ? wlen : 1) * sizeof(wchar_t));
    if (!winit) { free(title_s); free(init_s); return -1; }
    if (wlen > 0) MultiByteToWideChar(CP_UTF8, 0, init_s, -1, winit, wlen);
    else winit[0] = 0;
    {
        size_t wl = wcslen(winit);
        wchar_t *wfmt = (wchar_t *)malloc((wl * 2 + 2) * sizeof(wchar_t));
        if (!wfmt) { free(winit); free(title_s); free(init_s); return -1; }
        size_t wi = 0;
        for (size_t k = 0; k < wl; ++k) {
            wchar_t ch = winit[k];
            if (ch == L'\r') continue;
            if (ch == L'\n') { wfmt[wi++] = L'\r'; wfmt[wi++] = L'\n'; }
            else wfmt[wi++] = ch;
        }
        wfmt[wi] = 0;
        free(winit);
        winit = wfmt;
    }

    static int registered = 0;
    HINSTANCE hinst = GetModuleHandleW(NULL);
    if (!registered) {
        WNDCLASSEXW wc;
        memset(&wc, 0, sizeof(wc));
        wc.cbSize = sizeof(wc);
        wc.lpfnWndProc = native_edit_proc;
        wc.hInstance = hinst;
        wc.hCursor = LoadCursorW(NULL, IDC_ARROW);
        wc.hbrBackground = (HBRUSH)(COLOR_BTNFACE + 1);
        wc.lpszClassName = L"BloodNativeTextEdit";
        RegisterClassExW(&wc);
        registered = 1;
    }

    HWND owner = NULL;
    DWORD pid = GetCurrentProcessId();
    HWND fg = GetForegroundWindow();
    DWORD fpid = 0;
    if (fg) GetWindowThreadProcessId(fg, &fpid);
    if (fg && fpid == pid && IsWindowVisible(fg)) owner = fg;
    if (!owner) {
        OwnerSearch search = { pid, NULL };
        EnumWindows(find_owner_cb, (LPARAM)&search);
        owner = search.found;
    }
    UINT dpi = owner ? GetDpiForWindow(owner) : 96u;
    float scale = (float)dpi / 96.0f;
    int w = (int)(560.0f * scale);
    int h = (int)(390.0f * scale);
    int x = (int)(CW_USEDEFAULT), y = (int)(CW_USEDEFAULT);
    if (owner) {
        RECT or;
        if (GetWindowRect(owner, &or)) {
            x = or.left + ((or.right - or.left) - w) / 2;
            y = or.top + ((or.bottom - or.top) - h) / 2;
        }
    }

    NativeEditDlg dlg = { 0, 0, NULL };
    HWND hwnd = CreateWindowExW(WS_EX_DLGMODALFRAME, L"BloodNativeTextEdit", wtitle,
        WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
        x, y, w, h, owner, NULL, hinst, &dlg);
    if (!hwnd) { free(winit); free(title_s); free(init_s); return -1; }

    int pad = (int)(16.0f * scale);
    int btn_w = (int)(84.0f * scale);
    int btn_h = (int)(30.0f * scale);
    int btn_y = h - (int)(14.0f * scale) - btn_h - (int)(32.0f * scale);
    HFONT font = CreateFontW(-(int)(15.0f * scale), 0, 0, 0, 400, 0, 0, 0, DEFAULT_CHARSET,
                             OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY,
                             DEFAULT_PITCH | FF_DONTCARE, L"Segoe UI");
    HWND hint = CreateWindowExW(0, L"STATIC", L"Enter for a new line  ·  Ctrl+Enter to accept  ·  Esc to cancel",
        WS_CHILD | WS_VISIBLE, pad, pad / 2, w - 2 * pad, (int)(22.0f * scale),
        hwnd, NULL, hinst, NULL);
    HWND edit = CreateWindowExW(WS_EX_CLIENTEDGE, L"EDIT", L"",
        WS_CHILD | WS_VISIBLE | WS_VSCROLL | WS_HSCROLL | WS_TABSTOP |
        ES_MULTILINE | ES_AUTOVSCROLL | ES_AUTOHSCROLL | ES_WANTRETURN,
        pad, (int)(38.0f * scale), w - 2 * pad, btn_y - (int)(48.0f * scale),
        hwnd, (HMENU)1001, hinst, NULL);
    HWND ok = CreateWindowExW(0, L"BUTTON", L"OK",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP | BS_DEFPUSHBUTTON,
        w - pad - 2 * btn_w - (int)(8.0f * scale), btn_y, btn_w, btn_h,
        hwnd, (HMENU)IDOK, hinst, NULL);
    HWND cancel = CreateWindowExW(0, L"BUTTON", L"Cancel",
        WS_CHILD | WS_VISIBLE | WS_TABSTOP,
        w - pad - btn_w, btn_y, btn_w, btn_h,
        hwnd, (HMENU)IDCANCEL, hinst, NULL);
    if (!hint || !edit || !ok || !cancel) {
        DestroyWindow(hwnd); DeleteObject(font); free(winit); free(title_s); free(init_s); return -1;
    }
    SendMessageW(hint, WM_SETFONT, (WPARAM)font, TRUE);
    SendMessageW(edit, WM_SETFONT, (WPARAM)font, TRUE);
    SendMessageW(ok, WM_SETFONT, (WPARAM)font, TRUE);
    SendMessageW(cancel, WM_SETFONT, (WPARAM)font, TRUE);
    dlg.edit = edit;
    SetWindowTextW(edit, winit);

    if (owner) EnableWindow(owner, FALSE);
    ShowWindow(hwnd, SW_SHOW);
    UpdateWindow(hwnd);
    SetForegroundWindow(hwnd);
    SetFocus(edit);

    MSG msg;
    while (!dlg.done) {
        BOOL gm = GetMessageW(&msg, NULL, 0, 0);
        if (gm <= 0) break;
        if (msg.message == WM_KEYDOWN) {
            if (msg.wParam == VK_ESCAPE) { dlg.done = 1; dlg.ok = 0; continue; }
            if (msg.wParam == VK_RETURN && (GetKeyState(VK_CONTROL) & 0x8000)) {
                dlg.done = 1; dlg.ok = 1; continue;
            }
            if ((msg.wParam == 'A' || msg.wParam == 'a') && (GetKeyState(VK_CONTROL) & 0x8000)) {
                SendMessageW(edit, EM_SETSEL, 0, -1);
                continue;
            }
        }
        if (!IsDialogMessageW(hwnd, &msg)) {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    int32_t result = -1;
    if (dlg.ok) {
        int len = GetWindowTextLengthW(edit);
        wchar_t *wt = (wchar_t *)malloc((size_t)(len + 1) * sizeof(wchar_t));
        if (wt) {
            GetWindowTextW(edit, wt, len + 1);
            int need = WideCharToMultiByte(CP_UTF8, 0, wt, len, NULL, 0, NULL, NULL);
            if (need >= 0) {
                char *tmp = (char *)malloc((size_t)need + 1);
                if (tmp) {
                    WideCharToMultiByte(CP_UTF8, 0, wt, len, tmp, need + 1, NULL, NULL);
                    size_t oi = 0;
                    int too_small = 0;
                    for (int k = 0; k < need; ++k) {
                        if (tmp[k] == '\r') continue;
                        if (oi + 1 >= cap) { too_small = 1; break; }
                        out[oi++] = (uint8_t)tmp[k];
                    }
                    if (!too_small) { out[oi] = 0; result = (int32_t)oi; }
                    else result = -2;
                    free(tmp);
                }
            } else {
                result = -2;
            }
            free(wt);
        }
    }
    DestroyWindow(hwnd);
    DeleteObject(font);
    if (owner) {
        EnableWindow(owner, TRUE);
        SetForegroundWindow(owner);
    }
    free(winit); free(title_s); free(init_s);
    (void)cancel;
    return result;
}

typedef struct { int data_cw, ec_per_block, blocks1, data1, blocks2, data2; } QrSpecC;
static const QrSpecC QR_VERSIONS[10] = {
    { 16, 10, 1, 16, 0, 0 },
    { 28, 16, 1, 28, 0, 0 },
    { 44, 26, 1, 44, 0, 0 },
    { 64, 18, 2, 32, 0, 0 },
    { 86, 24, 2, 43, 0, 0 },
    { 108, 16, 4, 27, 0, 0 },
    { 124, 18, 4, 31, 0, 0 },
    { 154, 22, 2, 38, 2, 39 },
    { 182, 22, 3, 36, 2, 37 },
    { 216, 26, 4, 43, 1, 44 }
};
static const int QR_ALIGN_POS[10][3] = {
    { 0, 0, 0 }, { 6, 18, 0 }, { 6, 22, 0 }, { 6, 26, 0 }, { 6, 30, 0 },
    { 6, 34, 0 }, { 6, 22, 38 }, { 6, 24, 42 }, { 6, 26, 46 }, { 6, 28, 50 }
};
static const int QR_ALIGN_N[10] = { 0, 2, 2, 2, 2, 2, 3, 3, 3, 3 };

typedef struct {
    int size;
    uint8_t modules[57 * 57];
    uint8_t is_function[57 * 57];
} QrMatC;

static void qr_set_function(QrMatC *m, int x, int y, int dark) {
    if (x >= 0 && y >= 0 && x < m->size && y < m->size) {
        int i = y * m->size + x;
        m->modules[i] = dark ? 1 : 0;
        m->is_function[i] = 1;
    }
}

static void qr_push_bits(uint8_t *bits, int *n, uint32_t value, int count) {
    for (int i = count - 1; i >= 0; --i) bits[(*n)++] = (uint8_t)((value >> i) & 1u);
}

static uint8_t qr_gf_mul(uint8_t a, uint8_t b) {
    uint8_t r = 0;
    while (b != 0) {
        if (b & 1u) r ^= a;
        int high = (a & 0x80u) != 0;
        a = (uint8_t)(a << 1);
        if (high) a ^= 0x1du;
        b >>= 1;
    }
    return r;
}

static void qr_rs_generator(int degree, uint8_t *gen) {
    gen[0] = 1;
    int len = 1;
    uint8_t root = 1;
    uint8_t next[64];
    for (int step = 0; step < degree; ++step) {
        memset(next, 0, sizeof(next));
        for (int i = 0; i < len; ++i) {
            next[i] ^= gen[i];
            next[i + 1] ^= qr_gf_mul(gen[i], root);
        }
        len++;
        memcpy(gen, next, (size_t)len);
        root = qr_gf_mul(root, 2);
    }
}

static void qr_rs_remainder(const uint8_t *data, int len, const uint8_t *gen, int degree, uint8_t *rem) {
    memset(rem, 0, (size_t)degree);
    for (int k = 0; k < len; ++k) {
        uint8_t factor = data[k] ^ rem[0];
        for (int i = 0; i < degree - 1; ++i) rem[i] = rem[i + 1] ^ qr_gf_mul(gen[i + 1], factor);
        rem[degree - 1] = qr_gf_mul(gen[degree], factor);
    }
}

static void qr_draw_finder(QrMatC *m, int cx, int cy) {
    for (int dy = -4; dy <= 4; ++dy) {
        for (int dx = -4; dx <= 4; ++dx) {
            int adx = dx < 0 ? -dx : dx;
            int ady = dy < 0 ? -dy : dy;
            int dist = adx > ady ? adx : ady;
            qr_set_function(m, cx + dx, cy + dy, dist != 2 && dist != 4);
        }
    }
}

static void qr_draw_alignment(QrMatC *m, int cx, int cy) {
    for (int dy = -2; dy <= 2; ++dy) {
        for (int dx = -2; dx <= 2; ++dx) {
            int adx = dx < 0 ? -dx : dx;
            int ady = dy < 0 ? -dy : dy;
            qr_set_function(m, cx + dx, cy + dy, (adx > ady ? adx : ady) != 1);
        }
    }
}

static void qr_draw_format(QrMatC *m, uint32_t mask) {
    uint32_t rem = mask;
    for (int i = 0; i < 10; ++i) rem = (rem << 1) ^ ((rem >> 9) * 0x537u);
    uint32_t bits = ((mask << 10) | rem) ^ 0x5412u;
    int size = m->size;
    for (uint32_t i = 0; i < 6; ++i) qr_set_function(m, 8, (int)i, (int)((bits >> i) & 1u));
    qr_set_function(m, 8, 7, (int)((bits >> 6) & 1u));
    qr_set_function(m, 8, 8, (int)((bits >> 7) & 1u));
    qr_set_function(m, 7, 8, (int)((bits >> 8) & 1u));
    for (uint32_t i = 9; i < 15; ++i) qr_set_function(m, 14 - (int)i, 8, (int)((bits >> i) & 1u));
    for (uint32_t i = 0; i < 8; ++i) qr_set_function(m, size - 1 - (int)i, 8, (int)((bits >> i) & 1u));
    for (uint32_t i = 8; i < 15; ++i) qr_set_function(m, 8, size - 15 + (int)i, (int)((bits >> i) & 1u));
    qr_set_function(m, 8, size - 8, 1);
}

static void qr_draw_version(QrMatC *m, int version) {
    if (version < 7) return;
    uint32_t rem = (uint32_t)version;
    for (int i = 0; i < 12; ++i) rem = (rem << 1) ^ ((rem >> 11) * 0x1f25u);
    uint32_t bits = ((uint32_t)version << 12) | rem;
    for (uint32_t i = 0; i < 18; ++i) {
        int bit = (int)((bits >> i) & 1u);
        int a = m->size - 11 + (int)(i % 3u);
        int b = (int)(i / 3u);
        qr_set_function(m, a, b, bit);
        qr_set_function(m, b, a, bit);
    }
}

static void qr_draw_codewords(QrMatC *m, const uint8_t *codewords, int cw_len) {
    int size = m->size;
    int total_bits = cw_len * 8;
    int i = 0;
    int right = size - 1;
    while (right >= 1) {
        if (right == 6) right = 5;
        for (int vert = 0; vert < size; ++vert) {
            for (int j = 0; j < 2; ++j) {
                int x = right - j;
                int upward = ((right + 1) & 2) == 0;
                int y = upward ? size - 1 - vert : vert;
                int idx = y * size + x;
                if (!m->is_function[idx] && i < total_bits) {
                    m->modules[idx] = (uint8_t)((codewords[i >> 3] >> (7 - (i & 7))) & 1);
                    i++;
                }
            }
        }
        right -= 2;
    }
}

static int qr_mask_bit(uint32_t mask, int x, int y) {
    switch (mask) {
    case 0: return (x + y) % 2 == 0;
    case 1: return y % 2 == 0;
    case 2: return x % 3 == 0;
    case 3: return (x + y) % 3 == 0;
    case 4: return (x / 3 + y / 2) % 2 == 0;
    case 5: return (x * y) % 2 + (x * y) % 3 == 0;
    case 6: return ((x * y) % 2 + (x * y) % 3) % 2 == 0;
    default: return ((x + y) % 2 + (x * y) % 3) % 2 == 0;
    }
}

static void qr_apply_mask(QrMatC *m, uint32_t mask) {
    for (int y = 0; y < m->size; ++y) {
        for (int x = 0; x < m->size; ++x) {
            int i = y * m->size + x;
            if (!m->is_function[i] && qr_mask_bit(mask, x, y)) m->modules[i] = (uint8_t)!m->modules[i];
        }
    }
}

static int qr_penalty(const QrMatC *m) {
    int size = m->size;
    int score = 0;
    for (int y = 0; y < size; ++y) {
        int run = 1;
        for (int x = 1; x < size; ++x) {
            if (m->modules[y * size + x] == m->modules[y * size + x - 1]) run++;
            else {
                if (run >= 5) score += 3 + (run - 5);
                run = 1;
            }
        }
        if (run >= 5) score += 3 + (run - 5);
    }
    for (int x = 0; x < size; ++x) {
        int run = 1;
        for (int y = 1; y < size; ++y) {
            if (m->modules[y * size + x] == m->modules[(y - 1) * size + x]) run++;
            else {
                if (run >= 5) score += 3 + (run - 5);
                run = 1;
            }
        }
        if (run >= 5) score += 3 + (run - 5);
    }
    for (int y = 0; y < size - 1; ++y) {
        for (int x = 0; x < size - 1; ++x) {
            uint8_t c = m->modules[y * size + x];
            if (c == m->modules[y * size + x + 1] && c == m->modules[(y + 1) * size + x] && c == m->modules[(y + 1) * size + x + 1]) score += 3;
        }
    }
    static const uint8_t p1[11] = { 1,0,1,1,1,0,1,0,0,0,0 };
    static const uint8_t p2[11] = { 0,0,0,0,1,0,1,1,1,0,1 };
    for (int y = 0; y < size; ++y) {
        for (int x = 0; x < size - 10; ++x) {
            int m1 = 1, m2 = 1;
            for (int k = 0; k < 11; ++k) {
                uint8_t v = m->modules[y * size + x + k];
                if (v != p1[k]) m1 = 0;
                if (v != p2[k]) m2 = 0;
            }
            if (m1) score += 40;
            if (m2) score += 40;
        }
    }
    for (int x = 0; x < size; ++x) {
        for (int y = 0; y < size - 10; ++y) {
            int m1 = 1, m2 = 1;
            for (int k = 0; k < 11; ++k) {
                uint8_t v = m->modules[(y + k) * size + x];
                if (v != p1[k]) m1 = 0;
                if (v != p2[k]) m2 = 0;
            }
            if (m1) score += 40;
            if (m2) score += 40;
        }
    }
    int dark = 0;
    for (int i = 0; i < size * size; ++i) dark += m->modules[i] ? 1 : 0;
    int percent = dark * 100 / (size * size);
    int diff = percent - 50;
    if (diff < 0) diff = -diff;
    score += (diff / 5) * 10;
    return score;
}

static int qr_encode_c(const uint8_t *data, size_t len, uint8_t *out, size_t cap) {
    if (!data || len == 0 || len > 213 || !out) return -1;
    int vi = -1;
    for (int i = 0; i < 10; ++i) {
        int count_bits = (i + 1 <= 9) ? 8 : 16;
        if (4 + count_bits + (int)len * 8 <= QR_VERSIONS[i].data_cw * 8) { vi = i; break; }
    }
    if (vi < 0) return -1;
    int version = vi + 1;
    QrSpecC spec = QR_VERSIONS[vi];
    int count_bits = version <= 9 ? 8 : 16;
    int capacity_bits = spec.data_cw * 8;
    uint8_t bits[2048];
    int nb = 0;
    qr_push_bits(bits, &nb, 0b0100, 4);
    qr_push_bits(bits, &nb, (uint32_t)len, count_bits);
    for (size_t i = 0; i < len; ++i) qr_push_bits(bits, &nb, data[i], 8);
    int term = capacity_bits - nb;
    if (term > 4) term = 4;
    for (int i = 0; i < term; ++i) bits[nb++] = 0;
    while (nb % 8 != 0) bits[nb++] = 0;
    uint8_t data_cw[256];
    int nd = 0;
    for (int i = 0; i < nb; i += 8) {
        uint8_t b = 0;
        for (int j = 0; j < 8; ++j) if (bits[i + j]) b |= (uint8_t)(1u << (7 - j));
        data_cw[nd++] = b;
    }
    uint8_t pad = 0xec;
    while (nd < spec.data_cw) {
        data_cw[nd++] = pad;
        pad = pad == 0xec ? 0x11 : 0xec;
    }
    uint8_t gen[64];
    qr_rs_generator(spec.ec_per_block, gen);
    uint8_t blocks[5][64];
    int blen[5];
    uint8_t ecs[5][32];
    int nbk = 0;
    int offset = 0;
    for (int i = 0; i < spec.blocks1; ++i) {
        memcpy(blocks[nbk], data_cw + offset, (size_t)spec.data1);
        blen[nbk] = spec.data1;
        offset += spec.data1;
        nbk++;
    }
    for (int i = 0; i < spec.blocks2; ++i) {
        memcpy(blocks[nbk], data_cw + offset, (size_t)spec.data2);
        blen[nbk] = spec.data2;
        offset += spec.data2;
        nbk++;
    }
    for (int i = 0; i < nbk; ++i) qr_rs_remainder(blocks[i], blen[i], gen, spec.ec_per_block, ecs[i]);
    uint8_t codewords[512];
    int nc = 0;
    int max_data = 0;
    for (int i = 0; i < nbk; ++i) if (blen[i] > max_data) max_data = blen[i];
    for (int i = 0; i < max_data; ++i) {
        for (int b = 0; b < nbk; ++b) if (i < blen[b]) codewords[nc++] = blocks[b][i];
    }
    for (int i = 0; i < spec.ec_per_block; ++i) {
        for (int b = 0; b < nbk; ++b) codewords[nc++] = ecs[b][i];
    }
    QrMatC m;
    memset(&m, 0, sizeof(m));
    m.size = version * 4 + 17;
    for (int i = 0; i < m.size; ++i) {
        qr_set_function(&m, 6, i, i % 2 == 0);
        qr_set_function(&m, i, 6, i % 2 == 0);
    }
    qr_draw_finder(&m, 3, 3);
    qr_draw_finder(&m, m.size - 4, 3);
    qr_draw_finder(&m, 3, m.size - 4);
    int acount = QR_ALIGN_N[vi];
    for (int i = 0; i < acount; ++i) {
        for (int j = 0; j < acount; ++j) {
            if ((i == 0 && j == 0) || (i == 0 && j == acount - 1) || (i == acount - 1 && j == 0)) continue;
            qr_draw_alignment(&m, QR_ALIGN_POS[vi][i], QR_ALIGN_POS[vi][j]);
        }
    }
    qr_draw_format(&m, 0);
    qr_draw_version(&m, version);
    qr_draw_codewords(&m, codewords, nc);
    uint32_t best_mask = 0;
    int best_score = 0x7fffffff;
    for (uint32_t mask = 0; mask < 8; ++mask) {
        QrMatC trial = m;
        qr_apply_mask(&trial, mask);
        qr_draw_format(&trial, mask);
        int score = qr_penalty(&trial);
        if (score < best_score) { best_score = score; best_mask = mask; }
    }
    qr_apply_mask(&m, best_mask);
    qr_draw_format(&m, best_mask);
    int size = m.size;
    if ((size_t)(size * size) > cap) return -1;
    for (int i = 0; i < size * size; ++i) out[i] = m.modules[i];
    return size;
}

int32_t blood_win_qr_matrix(const uint8_t *text, size_t len, uint8_t *out, size_t cap) {
    return qr_encode_c(text, len, out, cap);
}

int32_t blood_win_open_url(const uint8_t *url, size_t len) {
    if (!url || len == 0 || len > 2047) return 0;
    char s[2048];
    memcpy(s, url, len);
    s[len] = 0;
    wchar_t w[2048];
    if (!to_wide(s, w, 2048)) return 0;
    HINSTANCE r = ShellExecuteW(NULL, L"open", w, NULL, NULL, SW_SHOWNORMAL);
    return ((INT_PTR)r > 32) ? 1 : 0;
}

int32_t blood_win_print_job(const uint8_t *spec, size_t len) {
    if (!spec || len < 10) return -1;
    char *copy = (char *)malloc(len + 1);
    if (!copy) return -1;
    memcpy(copy, spec, len);
    copy[len] = 0;
    char *p = copy;
    size_t rem = len;
    char *printer_utf8 = next_line(&p, &rem);
    double w_in = parse_d(next_line(&p, &rem));
    double h_in = parse_d(next_line(&p, &rem));
    int orient = parse_i(next_line(&p, &rem));
    double weights[3];
    weights[0] = parse_d(next_line(&p, &rem));
    weights[1] = parse_d(next_line(&p, &rem));
    weights[2] = parse_d(next_line(&p, &rem));
    int align = parse_i(next_line(&p, &rem));
    int border_on = parse_i(next_line(&p, &rem));
    double padding_in = parse_d(next_line(&p, &rem));
    double border_pt = parse_d(next_line(&p, &rem));
    double m_top = parse_d(next_line(&p, &rem));
    double m_bot = parse_d(next_line(&p, &rem));
    double m_left = parse_d(next_line(&p, &rem));
    double m_right = parse_d(next_line(&p, &rem));
    double voff = parse_d(next_line(&p, &rem));
    int valign[3];
    valign[0] = parse_i(next_line(&p, &rem));
    valign[1] = parse_i(next_line(&p, &rem));
    valign[2] = parse_i(next_line(&p, &rem));
    char *font_names[3];
    font_names[0] = next_line(&p, &rem);
    font_names[1] = next_line(&p, &rem);
    font_names[2] = next_line(&p, &rem);
    double pts[3];
    pts[0] = parse_d(next_line(&p, &rem));
    pts[1] = parse_d(next_line(&p, &rem));
    pts[2] = parse_d(next_line(&p, &rem));
    int bold[3];
    bold[0] = parse_i(next_line(&p, &rem));
    bold[1] = parse_i(next_line(&p, &rem));
    bold[2] = parse_i(next_line(&p, &rem));
    int qr_flags[3];
    qr_flags[0] = parse_i(next_line(&p, &rem));
    qr_flags[1] = parse_i(next_line(&p, &rem));
    qr_flags[2] = parse_i(next_line(&p, &rem));
    char *texts[3][64];
    int nlines[3] = {0, 0, 0};
    for (int i = 0; i < 3; ++i) {
        int n = parse_i(next_line(&p, &rem));
        if (n < 0) n = 0;
        if (n > 64) n = 64;
        nlines[i] = n;
        for (int j = 0; j < n; ++j) {
            char *line = next_line(&p, &rem);
            texts[i][j] = line ? line : "";
        }
    }
    int qr_size[3] = { 0, 0, 0 };
    char *qr_rows[3][64];
    for (int i = 0; i < 3; ++i) {
        int sz = parse_i(next_line(&p, &rem));
        if (qr_flags[i] && sz > 0 && sz <= 64) {
            qr_size[i] = sz;
            for (int r = 0; r < sz; ++r) {
                char *row = next_line(&p, &rem);
                qr_rows[i][r] = row ? row : "";
            }
        }
    }
    int nimg = parse_i(next_line(&p, &rem));
    if (nimg < 0) nimg = 0;
    if (nimg > 32) nimg = 32;
    char *img_paths[32];
    double img_x[32], img_y[32], img_w[32];
    for (int i = 0; i < nimg; ++i) {
        char *ip = next_line(&p, &rem);
        img_paths[i] = ip ? ip : "";
        img_x[i] = parse_d(next_line(&p, &rem));
        img_y[i] = parse_d(next_line(&p, &rem));
        img_w[i] = parse_d(next_line(&p, &rem));
    }
    if (!printer_utf8 || !*printer_utf8 || w_in <= 0.1 || h_in <= 0.1) { free(copy); return -1; }

    HDC dc = NULL;
    DEVMODEW *dm = NULL;
    wchar_t *wname = NULL;
    int rc = open_printer_dc(printer_utf8, w_in, h_in, orient, &dc, &dm, &wname);
    if (rc != 0) { free(copy); return rc; }

    int width = GetDeviceCaps(dc, HORZRES);
    int height = GetDeviceCaps(dc, VERTRES);
    int dx = GetDeviceCaps(dc, LOGPIXELSX);
    int dy = GetDeviceCaps(dc, LOGPIXELSY);
    if (width <= 0 || height <= 0 || dx <= 0 || dy <= 0) {
        DeleteDC(dc); free(dm); free(wname); free(copy); return -5;
    }

    int left_edge = (int)llround(m_left * dx);
    int right_edge = width - (int)llround(m_right * dx);
    int shift = (int)llround(voff * dy);
    int top_edge = (int)llround(m_top * dy) + shift;
    int bottom_edge = height - (int)llround(m_bot * dy) + shift;
    if (right_edge <= left_edge + 4 || height - (int)llround(m_bot * dy) <= (int)llround(m_top * dy) + 4) {
        DeleteDC(dc); free(dm); free(wname); free(copy); return -6;
    }

    DOCINFOW di;
    memset(&di, 0, sizeof(di));
    di.cbSize = sizeof(di);
    di.lpszDocName = L"Instant Label Printer";
    if (StartDocW(dc, &di) <= 0) {
        DeleteDC(dc); free(dm); free(wname); free(copy); return -7;
    }
    if (StartPage(dc) <= 0) {
        AbortDoc(dc); DeleteDC(dc); free(dm); free(wname); free(copy); return -7;
    }
    SetBkMode(dc, TRANSPARENT);
    SetTextColor(dc, RGB(0, 0, 0));

    int avail_h = bottom_edge - top_edge;
    double cum = 0.0;
    int ok = 1;
    for (int i = 0; i < 3; ++i) {
        double wt = weights[i];
        if (!(wt > 0.0)) continue;
        int y0 = top_edge + (int)llround(avail_h * cum);
        int y1 = top_edge + (int)llround(avail_h * (cum + wt));
        cum += wt;
        if (nlines[i] <= 0 && qr_size[i] <= 0) continue;
        if (!draw_section(dc, texts[i], nlines[i], qr_size[i], qr_rows[i], font_names[i] ? font_names[i] : "Segoe UI", bold[i], pts[i], border_on, padding_in,
                          border_pt, valign[i], align, left_edge, y0, right_edge, y1, dx, dy)) {
            ok = 0;
            break;
        }
    }
    for (int i = 0; ok && i < nimg; ++i) {
        if (!draw_image_file(dc, img_paths[i], img_x[i], img_y[i], img_w[i], width, height)) {
            ok = 0;
        }
    }
    int end_page = ok ? EndPage(dc) : 0;
    int end_doc = (ok && end_page > 0) ? EndDoc(dc) : 0;
    if (!ok || end_page <= 0 || end_doc <= 0) AbortDoc(dc);
    DeleteDC(dc);
    free(dm);
    free(wname);
    free(copy);
    return (ok && end_page > 0 && end_doc > 0) ? 0 : -8;
}
