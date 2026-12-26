#import <AppKit/AppKit.h>
#import <QuartzCore/QuartzCore.h>
#import "tokens.h"

static NSColor *rgb(unsigned int hex) {
    return [NSColor colorWithSRGBRed:(hex >> 16) / 255.0
                               green:((hex >> 8) & 255) / 255.0
                                blue:(hex & 255) / 255.0 alpha:1];
}

// Keep Tauri's button and click handlers. AppKit paints the badge at display scale.
void washol_badge(void *ptr, const char *title, const uint8_t *markBytes, size_t markLength) {
    NSStatusItem *item = (__bridge NSStatusItem *)ptr;
    NSStatusBarButton *button = item.button;
    NSString *text = [NSString stringWithUTF8String:title];
    BOOL dark = [[button.effectiveAppearance bestMatchFromAppearancesWithNames:
        @[NSAppearanceNameAqua, NSAppearanceNameDarkAqua]] isEqualToString:NSAppearanceNameDarkAqua];
    NSColor *fill = rgb(dark ? W_BRAND_DARK : W_BRAND_LIGHT);
    NSColor *ink = rgb(dark ? W_ON_BRAND_DARK : W_ON_BRAND_LIGHT);
    static NSImage *mark;
    if (!mark) {
        mark = [[NSImage alloc] initWithData:[NSData dataWithBytes:markBytes length:markLength]];
    }
    CGFloat labelX = W_INDICATOR_PADDING + (mark ? W_ICON_ROW + W_SPACE_1 : 0);
    NSAttributedString *label = [[NSAttributedString alloc] initWithString:text attributes:@{
        NSFontAttributeName: [NSFont monospacedDigitSystemFontOfSize:W_TYPE_LABEL weight:NSFontWeightBold],
        NSForegroundColorAttributeName: ink
    }];
    NSSize size = NSMakeSize(labelX + ceil(label.size.width) + W_INDICATOR_PADDING, W_INDICATOR_HEIGHT);
    NSImage *badge = [NSImage imageWithSize:size flipped:NO drawingHandler:^BOOL(NSRect rect) {
        [fill setFill];
        [[NSBezierPath bezierPathWithRoundedRect:rect xRadius:W_RADIUS_SMALL yRadius:W_RADIUS_SMALL] fill];
        CGImageRef mask = [mark CGImageForProposedRect:NULL context:nil hints:nil];
        if (mask) {
            NSRect markRect = NSMakeRect(W_INDICATOR_PADDING, (size.height-W_ICON_ROW)/2,
                                        W_ICON_ROW, W_ICON_ROW);
            CGContextRef context = NSGraphicsContext.currentContext.CGContext;
            CGContextSaveGState(context);
            CGContextClipToMask(context, markRect, mask);
            [ink setFill];
            NSRectFill(markRect);
            CGContextRestoreGState(context);
        }
        [label drawAtPoint:NSMakePoint(labelX, round((size.height-label.size.height)/2))];
        return YES;
    }];
    button.title = @"";
    button.imagePosition = NSImageOnly;
    button.image = badge;
    button.accessibilityLabel = @"Tampilkan atau sembunyikan jadwal Washol";
    button.accessibilityValue = text;
}

// Public AppKit layer clipping keeps the whole webview, including dialogs, inside the panel.
void washol_panel(void *ptr) {
    NSWindow *window = (__bridge NSWindow *)ptr;
    NSRect frame = window.frame;
    NSRect area = (window.screen ?: NSScreen.mainScreen).visibleFrame;
    frame.size.width = MIN(W_PANEL_WIDTH, area.size.width);
    frame.size.height = MIN(W_PANEL_HEIGHT, area.size.height);
    frame.origin.x = MAX(NSMinX(area), MIN(frame.origin.x, NSMaxX(area)-frame.size.width));
    frame.origin.y = MAX(NSMinY(area), MIN(frame.origin.y, NSMaxY(area)-frame.size.height));
    [window setFrame:frame display:YES];
    window.opaque = NO;
    window.backgroundColor = NSColor.clearColor;
    window.contentView.wantsLayer = YES;
    window.contentView.layer.cornerRadius = W_RADIUS_PANEL;
    window.contentView.layer.masksToBounds = YES;
    window.hasShadow = YES;
    [window invalidateShadow];
}

// Resolve symbols on this Mac once. Only their alpha channel is used as a CSS mask.
char *washol_symbols(void) {
    NSArray *names = @[@"sunrise.fill", @"sun.max.fill", @"sun.haze.fill", @"sunset.fill", @"moon.stars.fill",
                       @"minus", @"checkmark", @"location.fill", @"chevron.down", @"bell.fill",
                       @"bell.slash.fill", @"xmark", @"location.circle", @"magnifyingglass", @"gearshape"];
    NSMutableArray *encoded = [NSMutableArray array];
    for (NSString *name in names) {
        NSImage *icon = [NSImage imageWithSystemSymbolName:name accessibilityDescription:nil];
        if (!icon) return NULL;
        NSImageSymbolConfiguration *config = [NSImageSymbolConfiguration
            configurationWithPointSize:W_ICON_ACTION*3 weight:NSFontWeightMedium];
        icon = [icon imageWithSymbolConfiguration:config];
        NSBitmapImageRep *rep = [NSBitmapImageRep imageRepWithData:icon.TIFFRepresentation];
        NSData *png = [rep representationUsingType:NSBitmapImageFileTypePNG properties:@{}];
        if (!png) return NULL;
        [encoded addObject:[png base64EncodedStringWithOptions:0]];
    }
    return strdup([[encoded componentsJoinedByString:@","] UTF8String]);
}

bool washol_settings(bool location) {
    NSString *url = location ? @"x-apple.systempreferences:com.apple.preference.security?Privacy_LocationServices"
                             : @"x-apple.systempreferences:com.apple.Notifications-Settings.extension";
    return [NSWorkspace.sharedWorkspace openURL:[NSURL URLWithString:url]];
}

// App Controls are available without the optional local Control Strip integration.
#ifdef WASHOL_LOCAL
#import <dlfcn.h>
#import <objc/message.h>
typedef void (*SetPresence)(CFStringRef, bool);
typedef bool (*GetPresence)(CFStringRef);
static SetPresence setPresence;
static GetPresence getPresence;
static NSCustomTouchBarItem *stripItem;
#endif

@interface WasholTouch : NSObject
@property(nonatomic, weak) NSWindow *panel;
@property(nonatomic, strong) NSButton *control;
@end

static WasholTouch *touch;

@implementation WasholTouch
- (void)toggle:(id)sender {
    if (self.panel.visible) {
        [self.panel orderOut:nil];
    } else {
        [NSApp activate];
        [self.panel makeKeyAndOrderFront:nil];
    }
}

#ifdef WASHOL_LOCAL
- (void)restore:(NSNotification *)note {
    // Wait for the system to switch the Touch Bar presentation before asserting presence.
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 200 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
        if (touch == self && stripItem) {
            setPresence((__bridge CFStringRef)stripItem.identifier, true);
        }
    });
}

- (void)updateStripWithPrayer:(NSString *)prayer time:(NSString *)clock {
    NSButton *button = (NSButton *)stripItem.view;
    NSString *value = clock.length ? [NSString stringWithFormat:@"%@ pukul %@", prayer, clock] : prayer;
    if ([value isEqual:button.accessibilityValue]) return;
    button.accessibilityValue = value;
    NSArray *lines = clock.length ? @[prayer, clock] : @[prayer];
    button.image = [NSImage imageWithSize:NSMakeSize(54, 28) flipped:NO drawingHandler:^BOOL(NSRect rect) {
        [rgb(W_INDICATOR_LIGHT) setFill];
        [[NSBezierPath bezierPathWithRoundedRect:rect xRadius:W_RADIUS_SMALL yRadius:W_RADIUS_SMALL] fill];
        CGFloat row = rect.size.height / lines.count;
        for (NSUInteger i=0; i<lines.count; ++i) {
            NSDictionary *attrs = @{
                NSFontAttributeName: [NSFont monospacedDigitSystemFontOfSize:i ? W_TYPE_CAPTION : 11 weight:NSFontWeightSemibold],
                NSForegroundColorAttributeName: rgb(W_ON_INDICATOR_LIGHT)
            };
            NSSize size = [lines[i] sizeWithAttributes:attrs];
            CGFloat y = rect.size.height - (i + 0.5) * row;
            [lines[i] drawAtPoint:NSMakePoint(round(NSMidX(rect)-size.width/2), round(y-size.height/2)) withAttributes:attrs];
        }
        return YES;
    }];
}

- (void)installStrip {
    SEL add = NSSelectorFromString(@"addSystemTrayItem:");
    if (![NSTouchBarItem respondsToSelector:add]) return;
    void *framework = dlopen("/System/Library/PrivateFrameworks/DFRFoundation.framework/DFRFoundation", RTLD_LAZY);
    if (!framework) return;
    setPresence = (SetPresence)dlsym(framework, "DFRElementSetControlStripPresenceForIdentifier");
    if (!setPresence) return;
    getPresence = (GetPresence)dlsym(framework, "DFRElementGetControlStripPresenceForIdentifier");
    stripItem = [[NSCustomTouchBarItem alloc] initWithIdentifier:@"id.imangainer.washol.tauri.nextPrayer"];
    NSButton *button = [NSButton buttonWithTitle:@"Washol" target:self action:@selector(toggle:)];
    button.bordered = NO;
    button.imagePosition = NSImageOnly;
    button.imageScaling = NSImageScaleProportionallyDown;
    button.accessibilityLabel = @"Tampilkan atau sembunyikan jadwal Washol";
    stripItem.view = button;
    // Give the image-only item a visible size before AppKit lays out the Control Strip.
    [self updateStripWithPrayer:@"Washol" time:@""];
    ((void (*)(id, SEL, id))objc_msgSend)(NSTouchBarItem.class, add, stripItem);
    [self restore:nil];
    NSNotificationCenter *workspace = NSWorkspace.sharedWorkspace.notificationCenter;
    for (NSNotificationName name in @[NSWorkspaceDidActivateApplicationNotification,
                                      NSWorkspaceActiveSpaceDidChangeNotification,
                                      NSWorkspaceDidWakeNotification]) {
        [workspace addObserver:self selector:@selector(restore:) name:name object:nil];
    }
}
#endif

- (void)attach:(NSWindow *)window {
    self.panel = window;
    NSTouchBar *bar = [NSTouchBar new];
    NSCustomTouchBarItem *item = [[NSCustomTouchBarItem alloc] initWithIdentifier:@"id.imangainer.washol.tauri.countdown"];
    self.control = [NSButton buttonWithTitle:@"Washol" target:self action:@selector(toggle:)];
    self.control.bezelColor = rgb(W_INDICATOR_LIGHT);
    self.control.font = [NSFont monospacedDigitSystemFontOfSize:W_TYPE_LABEL weight:NSFontWeightSemibold];
    self.control.accessibilityLabel = @"Sembunyikan jadwal Washol";
    item.view = self.control;
    bar.templateItems = [NSSet setWithObject:item];
    bar.defaultItemIdentifiers = @[NSTouchBarItemIdentifierFlexibleSpace, item.identifier,
                                   NSTouchBarItemIdentifierFlexibleSpace];
    window.touchBar = bar;
#ifdef WASHOL_LOCAL
    [self installStrip];
    if ([NSProcessInfo.processInfo.arguments containsObject:@"--test-touchbar"]) {
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 3*NSEC_PER_SEC), dispatch_get_main_queue(), ^{
            NSButton *button = (NSButton *)stripItem.view;
            BOOL present = stripItem && getPresence && getPresence((__bridge CFStringRef)stripItem.identifier);
            fprintf(stderr, "Washol controls=%s attached=%d strip=%s presence=%d visible=%d size=%.0fx%.0f\n",
                    self.control.title.UTF8String, self.control.window != nil,
                    [[button accessibilityValue] UTF8String] ?: "-", present, button.window.visible,
                    button.bounds.size.width, button.bounds.size.height);
        });
    }
#endif
}
@end

void washol_attach_touch(void *ptr) {
    if (touch) return;
    touch = [WasholTouch new];
    [touch attach:(__bridge NSWindow *)ptr];
}

void washol_detach_touch(void) {
#ifdef WASHOL_LOCAL
    if (stripItem) {
        [NSWorkspace.sharedWorkspace.notificationCenter removeObserver:touch];
        setPresence((__bridge CFStringRef)stripItem.identifier, false);
        SEL remove = NSSelectorFromString(@"removeSystemTrayItem:");
        if ([NSTouchBarItem respondsToSelector:remove])
            ((void (*)(id, SEL, id))objc_msgSend)(NSTouchBarItem.class, remove, stripItem);
        stripItem = nil;
    }
#endif
    touch.panel.touchBar = nil;
    touch = nil;
}

void washol_touch(const char *title, const char *name __attribute__((unused)), const char *time) {
    if (!touch) return;
    NSString *text = [NSString stringWithUTF8String:title];
    NSString *clock = [NSString stringWithUTF8String:time];
    touch.control.title = clock.length ? [NSString stringWithFormat:@"%@  •  %@", text, clock] : text;
    touch.control.accessibilityValue = touch.control.title;
#ifdef WASHOL_LOCAL
    if (stripItem) [touch updateStripWithPrayer:[NSString stringWithUTF8String:name] time:clock];
#endif
}
