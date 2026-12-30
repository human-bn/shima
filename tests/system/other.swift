import Cocoa

func say(_ values: [String: Any]) {
  let data = try! JSONSerialization.data(withJSONObject: values)
  FileHandle.standardOutput.write(data + Data([10]))
}

final class Other: NSObject, NSApplicationDelegate, NSWindowDelegate {
  var window: NSWindow!
  let field = NSTextField(string: "")

  func applicationDidFinishLaunching(_: Notification) {
    let screen = NSScreen.main!.frame
    window = NSWindow(
      contentRect: NSRect(x: 0, y: 0, width: screen.width, height: screen.height - 60),
      styleMask: [.titled, .resizable, .fullSizeContentView], backing: .buffered, defer: false)
    window.collectionBehavior = .fullScreenPrimary
    window.backgroundColor = NSColor(white: 0.9, alpha: 1)
    window.delegate = self
    window.contentView!.addSubview(field)
    field.frame = NSRect(x: 100, y: 100, width: 200, height: 24)
    window.makeKeyAndOrderFront(nil)
    NSApp.activate(ignoringOtherApps: true)
    window.makeFirstResponder(field)
    if CommandLine.arguments.contains("full") {
      window.toggleFullScreen(nil)
    } else {
      // While macOS shows a notification, an invisible window of it covers the whole screen.
      window.level = NSWindow.Level(rawValue: NSWindow.Level.mainMenu.rawValue - 1)
    }
    DispatchQueue.global().async {
      while let line = readLine() { DispatchQueue.main.async { self.answer(line) } }
      exit(0)
    }
  }

  func windowDidEnterFullScreen(_: Notification) { say(["full": true]) }

  func answer(_ line: String) {
    if line == "quit" { exit(0) }
    if line == "take" {
      NSApp.activate(ignoringOtherApps: true)
      window.makeKeyAndOrderFront(nil)
      window.makeFirstResponder(field)
    }
    say([
      "number": window.windowNumber, "key": window.isKeyWindow, "active": NSApp.isActive,
      "full": window.styleMask.contains(.fullScreen),
      "front": NSWorkspace.shared.frontmostApplication?.processIdentifier == getpid(),
      "seen": window.isOnActiveSpace,
    ])
  }
}

let app = NSApplication.shared
let other = Other()
app.setActivationPolicy(.regular)
app.delegate = other
app.run()
