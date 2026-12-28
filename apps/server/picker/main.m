#import <AppKit/AppKit.h>
#import <UniformTypeIdentifiers/UniformTypeIdentifiers.h>

int main(int argc, const char *argv[]) {
    @autoreleasepool {
        if (argc < 2) return 2;
        BOOL world = strcmp(argv[1], "world") == 0;
        if (world ? argc != 2 : (argc != 3 || strcmp(argv[1], "jar") != 0)) return 2;
        NSString *version = world ? nil : [NSString stringWithUTF8String:argv[2]];

        NSApplication *app = NSApplication.sharedApplication;
        [app setActivationPolicy:NSApplicationActivationPolicyAccessory];
        [app finishLaunching];
        [app activate];
        NSOpenPanel *panel = NSOpenPanel.openPanel;
        panel.title = world ? @"Open a world" : [NSString stringWithFormat:@"Choose %@.jar", version];
        panel.message = world ? @"Choose a Java world folder or ZIP from 1.21 through 26.4.1." : [NSString stringWithFormat:@"Select the client JAR for Minecraft Java %@.", version];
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
