#import <AppKit/AppKit.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>

// AppKit sends Quit directly to the application, bypassing Tauri's window close event
@interface BCQuitDelegate : NSObject <NSApplicationDelegate>
@property(strong) id<NSApplicationDelegate> original;
@property(weak) NSWindow *window;
@end

@implementation BCQuitDelegate
- (BOOL)respondsToSelector:(SEL)action {
    return [super respondsToSelector:action] || [self.original respondsToSelector:action];
}
- (id)forwardingTargetForSelector:(SEL)action {
    return [self.original respondsToSelector:action] ? self.original :
        [super forwardingTargetForSelector:action];
}
- (NSApplicationTerminateReply)applicationShouldTerminate:(NSApplication *)app {
    NSWindow *window = self.window;
    if (!window) return NSTerminateNow;
    dispatch_async(dispatch_get_main_queue(), ^{
        if ([window.attachedSheet isKindOfClass:NSOpenPanel.class]) {
            [(NSOpenPanel *)window.attachedSheet cancel:nil];
        }
        [window performClose:nil];
    });
    return NSTerminateCancel;
}
@end

void bc_guard_quit(void *window) {
    // NSApplication holds its delegate weakly
    static BCQuitDelegate *guard;
    guard = [BCQuitDelegate new];
    guard.original = NSApp.delegate;
    guard.window = (__bridge NSWindow *)window;
    NSApp.delegate = guard;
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
bool bc_alert(const char *title, const char *detail, bool discard) {
    @autoreleasepool {
        NSAlert *alert = [NSAlert new];
        alert.messageText = [NSString stringWithUTF8String:title];
        alert.informativeText = [NSString stringWithUTF8String:detail];
        if (discard) {
            NSButton *stay = [alert addButtonWithTitle:@"Keep Editing"];
            stay.keyEquivalent = @"\e";
            NSButton *quit = [alert addButtonWithTitle:@"Discard and Quit"];
            quit.hasDestructiveAction = YES;
        } else {
            [alert addButtonWithTitle:@"OK"];
        }
        return [alert runModal] == NSAlertSecondButtonReturn;
    }
}
