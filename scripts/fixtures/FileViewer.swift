import AppKit

final class Delegate: NSObject, NSApplicationDelegate {
    private let folder = Bundle.main.bundleURL.deletingLastPathComponent()
    private var windows: [NSWindow] = []
    private var counts: [String: Int] = [:]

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
        fixture.addItem(withTitle: "Mark Done", action: #selector(markDone), keyEquivalent: "d").target = self
        let alternate = fixture.addItem(withTitle: "Mark Alternate", action: #selector(markAlternate), keyEquivalent: "d")
        alternate.target = self
        alternate.keyEquivalentModifierMask = [.command, .option]
        alternate.isAlternate = true
        fixture.addItem(withTitle: "Ask", action: #selector(ask), keyEquivalent: "").target = self
        let bar = NSMenu()
        for submenu in [application, fixture] {
            bar.addItem(withTitle: submenu.title, action: nil, keyEquivalent: "").submenu = submenu
        }
        return bar
    }

    @objc private func markDone() {
        count("marked")
        NSApp.keyWindow?.title = "E2E Marked"
    }

    @objc private func markAlternate() {
        count("alternate")
    }

    @objc private func ask() {
        count("asked")
        let alert = NSAlert()
        alert.messageText = "E2E Question"
        alert.runModal()
    }

    private func count(_ name: String) {
        counts[name, default: 0] += 1
        let file = folder.appendingPathComponent("\(name).json")
        try? JSONEncoder().encode(counts[name]).write(to: file, options: .atomic)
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
