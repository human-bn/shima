import Cocoa

/// With "film", a part of the pattern is black, as the system shows a protected film in a picture.
let film = CommandLine.arguments.contains("film")

/// Hides everything of the user: one window with a known pattern on every display, above all others.
final class Pattern: NSView {
  override var isFlipped: Bool { true }
  override func draw(_: NSRect) {
    let side = 60.0
    for line in 0...Int(bounds.height / side) {
      for column in 0...Int(bounds.width / side) {
        NSColor(srgbRed: Double(column % 8) / 8, green: Double(line % 8) / 8, blue: 0.25, alpha: 1).setFill()
        NSRect(x: Double(column) * side, y: Double(line) * side, width: side, height: side).fill()
      }
    }
    if film {
      NSColor.black.setFill()
      NSRect(x: 300, y: 300, width: 300, height: 300).fill()
    }
  }
}

let app = NSApplication.shared
app.setActivationPolicy(.accessory)
let title = CommandLine.arguments.dropFirst().first ?? "Cover"
let shield = NSWindow.Level(rawValue: Int(CGShieldingWindowLevel()))
// The window below stands for the page, and it has the usual level of windows.
let covers = NSScreen.screens.flatMap { screen in [(screen, .normal), (screen, shield)] }.map { screen, level in
  let window = NSWindow(contentRect: screen.frame, styleMask: .borderless, backing: .buffered, defer: false)
  window.level = level
  window.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary]
  window.contentView = Pattern()
  window.title = title
  window.orderFrontRegardless()
  return window
}
DispatchQueue.global().async {
  while let _ = readLine() {}
  exit(0)
}
print("ready")
fflush(stdout)
app.run()
