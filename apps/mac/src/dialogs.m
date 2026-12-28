#import <AppKit/AppKit.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>
#import <WebKit/WebKit.h>

static void cancelPicker(NSWindow *window) {
    if ([window.attachedSheet isKindOfClass:NSOpenPanel.class]) {
        [(NSOpenPanel *)window.attachedSheet cancel:nil];
    }
}

// AppKit sends Quit directly to the application, bypassing Tauri's window close event
@interface BCQuitDelegate : NSObject <NSApplicationDelegate>
@property(strong) id<NSApplicationDelegate> original;
@property(weak) WKWebView *view;
@property(copy) NSString *check;
@property(strong) NSTimer *pending;
@end

@implementation BCQuitDelegate
- (BOOL)respondsToSelector:(SEL)action {
    return [super respondsToSelector:action] || [self.original respondsToSelector:action];
}
- (id)forwardingTargetForSelector:(SEL)action {
    return [self.original respondsToSelector:action] ? self.original :
        [super forwardingTargetForSelector:action];
}
- (void)answerQuit:(NSTimer *)request edits:(NSNumber *)edits {
    // a late answer from WebKit must not resolve a newer request or show two alerts
    if (self.pending != request || !request.valid) return;
    [request invalidate];
    BOOL quit = YES;
    if (!edits || edits.boolValue) {
        NSAlert *alert = [NSAlert new];
        alert.messageText = edits ? @"Discard unsaved changes?" : @"Quit Bluecrafting?";
        alert.informativeText = edits ? @"Your edits will be lost if you quit without saving." :
            @"Bluecrafting could not check for unsaved changes. Quitting may discard your edits.";
        NSButton *stay = [alert addButtonWithTitle:@"Keep Editing"];
        stay.keyEquivalent = @"\e";
        NSButton *discard = [alert addButtonWithTitle:@"Discard and Quit"];
        discard.hasDestructiveAction = YES;
        quit = [alert runModal] == NSAlertSecondButtonReturn;
    }
    self.pending = nil;
    [NSApp replyToApplicationShouldTerminate:quit];
}
- (NSApplicationTerminateReply)applicationShouldTerminate:(NSApplication *)app {
    if (self.pending) return NSTerminateLater;
    if (!self.view.window) return NSTerminateNow;
    cancelPicker(self.view.window);
    NSTimer *request = [NSTimer timerWithTimeInterval:4 repeats:NO block:^(NSTimer *timer) {
        [self answerQuit:timer edits:nil];
    }];
    self.pending = request;
    // AppKit runs a modal loop while waiting for the answer, including during logout
    [NSRunLoop.mainRunLoop addTimer:request forMode:NSModalPanelRunLoopMode];
    [NSRunLoop.mainRunLoop addTimer:request forMode:NSDefaultRunLoopMode];
    [self.view evaluateJavaScript:self.check completionHandler:^(id result, NSError *error) {
        NSNumber *edits = !error && [result isKindOfClass:NSNumber.class] ? result : nil;
        [self answerQuit:request edits:edits];
    }];
    return NSTerminateLater;
}
@end

void bc_guard_quit(void *view, const char *check) {
    // NSApplication holds its delegate weakly
    static BCQuitDelegate *guard;
    guard = [BCQuitDelegate new];
    guard.original = NSApp.delegate;
    guard.view = (__bridge WKWebView *)view;
    guard.check = [NSString stringWithUTF8String:check];
    NSApp.delegate = guard;
}

void bc_request_quit(void) {
    // let the window finish handling the close event before starting a modal loop
    dispatch_async(dispatch_get_main_queue(), ^{ [NSApp terminate:nil]; });
}

bool bc_reopen(void) {
    cancelPicker(NSApp.mainWindow);
    NSAlert *alert = [NSAlert new];
    alert.messageText = @"The Bluecrafting window stopped working.";
    alert.informativeText = @"Reopen your library to continue. Changes since your last save may be lost.";
    [alert addButtonWithTitle:@"Reopen"];
    [alert addButtonWithTitle:@"Quit"].keyEquivalent = @"\e";
    return [alert runModal] == NSAlertFirstButtonReturn;
}

// the caller is a blocking server worker. keep the main event loop running during the sheet
int bc_pick(int kind, const char *release, const void *context,
            bool (*cancelled)(const void *), char **result) {
    if (NSThread.isMainThread) return -1;
    dispatch_semaphore_t done = dispatch_semaphore_create(0);
    __block int status = -1;
    dispatch_async(dispatch_get_main_queue(), ^{
        NSWindow *window = NSApp.mainWindow;
        if (!window || window.attachedSheet || cancelled(context)) {
            if (cancelled(context)) status = 0;
            dispatch_semaphore_signal(done);
            return;
        }
        NSOpenPanel *panel = NSOpenPanel.openPanel;
        panel.allowsMultipleSelection = NO;
        panel.resolvesAliases = NO;
        panel.canChooseDirectories = kind != 1;
        panel.canChooseFiles = kind != 2;
        if (kind == 0) {
            panel.title = @"Open a world";
            panel.message = @"Choose a Minecraft Java world folder or ZIP.";
            panel.allowedContentTypes = @[UTTypeFolder, UTTypeZIP];
        } else if (kind == 1) {
            NSString *version = [NSString stringWithUTF8String:release];
            panel.title = [NSString stringWithFormat:@"Choose %@.jar", version];
            panel.message = [NSString stringWithFormat:@"Select the client JAR for Minecraft Java %@.", version];
            panel.allowedContentTypes = @[[UTType typeWithFilenameExtension:@"jar"]];
        } else {
            panel.title = @"Import Library";
            panel.prompt = @"Import";
            panel.message = @"Close the old app and choose its data folder. Bluecrafting copies new builds and game files. Both the original folder and existing builds stay unchanged.";
        }
        NSTimer *timer = [NSTimer scheduledTimerWithTimeInterval:0.1 repeats:YES block:^(NSTimer *t) {
            if (t.valid && cancelled(context)) [panel cancel:nil];
        }];
        [panel beginSheetModalForWindow:window completionHandler:^(NSModalResponse reply) {
            [timer invalidate];
            if (reply == NSModalResponseOK && panel.URL.isFileURL) {
                const char *path = panel.URL.fileSystemRepresentation;
                if (path && (*result = strdup(path))) status = 1;
            } else if (reply == NSModalResponseCancel) {
                status = 0;
            }
            dispatch_semaphore_signal(done);
        }];
    });
    dispatch_semaphore_wait(done, DISPATCH_TIME_FOREVER);
    return status;
}

// alerts are always presented on the AppKit thread
void bc_alert(const char *title, const char *detail) {
    @autoreleasepool {
        NSAlert *alert = [NSAlert new];
        alert.messageText = [NSString stringWithUTF8String:title];
        alert.informativeText = [NSString stringWithUTF8String:detail];
        [alert addButtonWithTitle:@"OK"];
        [alert runModal];
    }
}
