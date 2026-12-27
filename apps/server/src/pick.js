// Run only in macOS JavaScript for Automation, never in the browser.
ObjC.import('AppKit')
function run([kind]) {
    const world = kind === 'world'
    const app = $.NSApplication.sharedApplication
    app.setActivationPolicy($.NSApplicationActivationPolicyAccessory)
    app.activateIgnoringOtherApps(true)
    const panel = $.NSOpenPanel.openPanel
    panel.title = world ? 'Open a world' : 'Choose the Minecraft 1.21 client JAR'
    panel.canChooseDirectories = world
    panel.canChooseFiles = true
    panel.allowsMultipleSelection = false
    panel.resolvesAliases = false
    panel.allowedFileTypes = $([world ? 'zip' : 'jar'])
    return panel.runModal === $.NSModalResponseOK ? ObjC.unwrap(panel.URL.path) : ''
}
