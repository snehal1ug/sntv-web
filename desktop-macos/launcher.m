#import <Cocoa/Cocoa.h>

@interface AppDelegate : NSObject <NSApplicationDelegate>
@property (nonatomic, strong) NSTask *serverTask;
@property (nonatomic, strong) NSString *appURL;
@property (nonatomic, assign) BOOL skipInitialReopen;
@end

@implementation AppDelegate

- (void)openPlayerWindow:(id)sender {
    (void)sender;
    NSArray<NSString *> *candidates = @[
        @"/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        @"/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
        @"/Applications/Brave Browser.app/Contents/MacOS/Brave Browser",
    ];
    NSFileManager *fm = [NSFileManager defaultManager];
    for (NSString *exe in candidates) {
        if ([fm fileExistsAtPath:exe]) {
            NSTask *t = [[NSTask alloc] init];
            t.executableURL = [NSURL fileURLWithPath:exe];
            t.arguments = @[
                [NSString stringWithFormat:@"--app=%@", self.appURL],
                @"--window-size=1280,760",
            ];
            NSError *err = nil;
            if ([t launchAndReturnError:&err]) {
                return;
            }
        }
    }
    [[NSWorkspace sharedWorkspace] openURL:[NSURL URLWithString:self.appURL]];
}

- (void)buildMenu {
    NSMenu *menubar = [[NSMenu alloc] init];
    NSMenuItem *appMenuItem = [[NSMenuItem alloc] init];
    [menubar addItem:appMenuItem];
    [NSApp setMainMenu:menubar];

    NSMenu *appMenu = [[NSMenu alloc] initWithTitle:@"SNTV Player"];
    NSMenuItem *openItem = [[NSMenuItem alloc] initWithTitle:@"Open SNTV Player Window"
                                                      action:@selector(openPlayerWindow:)
                                               keyEquivalent:@"o"];
    openItem.target = self;
    [appMenu addItem:openItem];
    [appMenu addItem:[NSMenuItem separatorItem]];
    [appMenu addItemWithTitle:@"Quit SNTV Player"
                       action:@selector(terminate:)
                keyEquivalent:@"q"];
    [appMenuItem setSubmenu:appMenu];
}

- (void)applicationDidFinishLaunching:(NSNotification *)notification {
    (void)notification;
    self.appURL = @"http://127.0.0.1:8080/";
    self.skipInitialReopen = YES;
    [self buildMenu];

    NSString *execDir = [[[NSBundle mainBundle] executablePath] stringByDeletingLastPathComponent];
    NSString *backend = [execDir stringByAppendingPathComponent:@"sntv-player-bin"];

    NSTask *task = [[NSTask alloc] init];
    task.executableURL = [NSURL fileURLWithPath:backend];
    task.arguments = @[@"--port", @"8080", @"--auto-exit"];
    task.terminationHandler = ^(NSTask *finishedTask) {
        (void)finishedTask;
        dispatch_async(dispatch_get_main_queue(), ^{
            self.serverTask = nil;
            [NSApp terminate:nil];
        });
    };
    NSError *err = nil;
    if ([task launchAndReturnError:&err]) {
        self.serverTask = task;
    } else {
        NSAlert *alert = [[NSAlert alloc] init];
        alert.messageText = @"Failed to start SNTV Player backend";
        alert.informativeText = err ? err.localizedDescription : @"Unknown launch error.";
        [alert runModal];
        [NSApp terminate:nil];
    }
}

- (BOOL)applicationShouldHandleReopen:(NSApplication *)sender hasVisibleWindows:(BOOL)flag {
    (void)sender;
    (void)flag;
    if (self.skipInitialReopen) {
        self.skipInitialReopen = NO;
        return YES;
    }
    [self openPlayerWindow:nil];
    return YES;
}

- (void)applicationWillTerminate:(NSNotification *)notification {
    (void)notification;
    if (self.serverTask && self.serverTask.isRunning) {
        [self.serverTask terminate];
        [self.serverTask waitUntilExit];
    }
}

@end

int main(int argc, const char *argv[]) {
    @autoreleasepool {
        (void)argc;
        (void)argv;
        NSApplication *app = [NSApplication sharedApplication];
        [app setActivationPolicy:NSApplicationActivationPolicyRegular];
        AppDelegate *delegate = [[AppDelegate alloc] init];
        [app setDelegate:delegate];
        [app run];
    }
    return 0;
}
