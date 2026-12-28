import AppKit

final class Delegate: NSObject, NSApplicationDelegate {
    private let folder = Bundle.main.bundleURL.deletingLastPathComponent()
    private var windows: [NSWindow] = []
    private var marks = 0

    func applicationDidFinishLaunching(_ notification: Notification) {
        guard CommandLine.arguments.contains("--windows") else { return }
        NSApp.setActivationPolicy(.regular)
        NSApp.mainMenu = menu()
        windows = ["E2E Alpha", "E2E Beta"].enumerated().map { index, title in
            let frame = NSRect(x: 160 + 420 * index, y: 520 - 120 * index, width: 380, height: 220)
            let window = NSWindow(contentRect: frame, styleMask: [.titled, .closable], backing: .buffered, defer: false)
            window.title = title
            window.isReleasedWhenClosed = false
            window.makeKeyAndOrderFront(nil)
            return window
        }
        NSApp.activate(ignoringOtherApps: true)
    }

    private func menu() -> NSMenu {
        let application = NSMenu(title: "DupinE2EViewer")
        application.addItem(withTitle: "Quit", action: #selector(NSApplication.terminate), keyEquivalent: "q")
        let fixture = NSMenu(title: "Fixture")
        fixture.addItem(withTitle: "Mark Done", action: #selector(markDone), keyEquivalent: "").target = self
        let bar = NSMenu()
        for submenu in [application, fixture] {
            bar.addItem(withTitle: submenu.title, action: nil, keyEquivalent: "").submenu = submenu
        }
        return bar
    }

    @objc private func markDone() {
        marks += 1
        try? JSONEncoder().encode(marks).write(to: folder.appendingPathComponent("marked.json"), options: .atomic)
        NSApp.keyWindow?.title = "E2E Marked"
    }

    func application(_ sender: NSApplication, openFiles filenames: [String]) {
        do {
            try JSONEncoder().encode(filenames).write(to: folder.appendingPathComponent("opened.json"), options: .atomic)
            sender.reply(toOpenOrPrint: .success)
        } catch {
            sender.reply(toOpenOrPrint: .failure)
        }
    }
}

let application = NSApplication.shared
let delegate = Delegate()
application.delegate = delegate
application.run()
