#import <AppKit/AppKit.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>

int main(int argc, const char *argv[]) {
    @autoreleasepool {
        if (argc != 2) return 2;
        BOOL world = strcmp(argv[1], "world") == 0;
        if (!world && strcmp(argv[1], "jar") != 0) return 2;

        NSApplication *app = NSApplication.sharedApplication;
        [app setActivationPolicy:NSApplicationActivationPolicyAccessory];
        [app finishLaunching];
        [app activate];
        NSOpenPanel *panel = NSOpenPanel.openPanel;
        panel.title = world ? @"Open a world" : @"Choose the Minecraft 1.21 client JAR";
        panel.message = world ? @"Choose a Java world folder or ZIP from 1.21 through 26.4.1." : @"Choose the Java 1.21 client JAR.";
        panel.canChooseDirectories = world;
        panel.canChooseFiles = YES;
        panel.allowsMultipleSelection = NO;
        panel.resolvesAliases = NO;
        panel.allowedContentTypes = world
            ? @[UTTypeFolder, UTTypeZIP]
            : @[[UTType typeWithFilenameExtension:@"jar"]];
        if ([panel runModal] == NSModalResponseOK) {
            puts(panel.URL.path.UTF8String);
        }
    }
    return 0;
}
