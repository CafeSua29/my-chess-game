import Capacitor
import UIKit
import WebKit

/// chess-host on a thread of the app: iOS lets an app start no program (crates/embed). So the engines,
/// which are programs of others, are not here, and the bots are those of the host itself.
final class ChessHost {
    /// What the C side hands back with every line.
    private final class Listener {
        let onLine: (String) -> Void
        let onGone: () -> Void

        init(onLine: @escaping (String) -> Void, onGone: @escaping () -> Void) {
            self.onLine = onLine
            self.onGone = onGone
        }
    }

    private let host: OpaquePointer
    private let listener: Unmanaged<Listener>

    init(arguments: [String], onLine: @escaping (String) -> Void, onGone: @escaping () -> Void) {
        let listener = Unmanaged.passRetained(Listener(onLine: onLine, onGone: onGone))
        let copies = arguments.map { strdup($0) }
        defer { copies.forEach { free($0) } }
        let pointers = copies.map { UnsafePointer($0) }
        self.listener = listener
        host = chess_host_open(pointers.count, pointers, { context, line in
            guard let context else { return }
            let listener = Unmanaged<Listener>.fromOpaque(context).takeUnretainedValue()
            if let line {
                listener.onLine(String(cString: line))
            } else {
                listener.onGone()
            }
        }, listener.toOpaque())
    }

    func send(_ line: String) {
        _ = chess_host_send(host, line)
    }

    deinit {
        // The host may be thinking about a move and is waited for: not on the thread of the page.
        let host = self.host
        let listener = self.listener
        DispatchQueue.global().async {
            chess_host_close(host)
            listener.release()
        }
    }
}

/// What the page asks of iOS: app/src/mobile/native.ts says what each call is for.
@objc(FogChessPlugin)
public class FogChessPlugin: CAPPlugin, CAPBridgedPlugin {
    public let identifier = "FogChessPlugin"
    public let jsName = "FogChess"
    public let pluginMethods: [CAPPluginMethod] = [
        CAPPluginMethod(name: "environment", returnType: CAPPluginReturnPromise),
        CAPPluginMethod(name: "openHost", returnType: CAPPluginReturnPromise),
        CAPPluginMethod(name: "sendToHost", returnType: CAPPluginReturnPromise),
        CAPPluginMethod(name: "closeHost", returnType: CAPPluginReturnPromise),
        CAPPluginMethod(name: "readFile", returnType: CAPPluginReturnPromise),
        CAPPluginMethod(name: "writeFile", returnType: CAPPluginReturnPromise),
        CAPPluginMethod(name: "takeImage", returnType: CAPPluginReturnPromise),
        CAPPluginMethod(name: "copyImage", returnType: CAPPluginReturnPromise),
        CAPPluginMethod(name: "shareFile", returnType: CAPPluginReturnPromise)
    ]

    private var host: ChessHost?

    /// Set by whoever starts the app from Xcode or with `simctl launch`, never on the phone of a player.
    @objc func environment(_ call: CAPPluginCall) {
        call.resolve(ProcessInfo.processInfo.environment.filter { $0.key.hasPrefix("FOG_CHESS_") })
    }

    // MARK: - chess-host

    @objc func openHost(_ call: CAPPluginCall) {
        let run = call.getInt("run", 0)
        guard let data = Bundle.main.url(forResource: "data", withExtension: nil) else {
            call.reject("the app has no data")
            return
        }
        do {
            let saves = try folder("saves")
            host = ChessHost(
                arguments: ["--data", data.path, "--saves", saves.path],
                onLine: { [weak self] line in self?.notifyListeners("line", data: ["run": run, "line": line]) },
                onGone: { [weak self] in
                    self?.notifyListeners("gone", data: ["run": run, "reason": "the chess host stopped"])
                }
            )
            call.resolve()
        } catch {
            call.reject(error.localizedDescription, nil, error)
        }
    }

    @objc func sendToHost(_ call: CAPPluginCall) {
        guard let host else {
            call.reject("no host runs")
            return
        }
        host.send(call.getString("line", ""))
        call.resolve()
    }

    @objc func closeHost(_ call: CAPPluginCall) {
        host = nil
        call.resolve()
    }

    // MARK: - files of the app

    /// A folder only this app can read, which iOS does not clear.
    private func folder(_ name: String) throws -> URL {
        let support = try FileManager.default.url(
            for: .applicationSupportDirectory, in: .userDomainMask, appropriateFor: nil, create: true
        )
        let folder = support.appendingPathComponent(name, isDirectory: true)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        return folder
    }

    private func kept(_ call: CAPPluginCall) throws -> URL {
        let name = call.getString("name", "")
        guard name.range(of: "^[a-z.]+$", options: .regularExpression) != nil else {
            throw CocoaError(.fileNoSuchFile)
        }
        return try folder("kept").appendingPathComponent(name)
    }

    @objc func readFile(_ call: CAPPluginCall) {
        do {
            let file = try kept(call)
            guard FileManager.default.fileExists(atPath: file.path) else {
                call.resolve()
                return
            }
            let text = try String(contentsOf: file, encoding: .utf8)
            call.resolve(["text": text])
        } catch {
            call.reject(error.localizedDescription, nil, error)
        }
    }

    @objc func writeFile(_ call: CAPPluginCall) {
        do {
            let file = try kept(call)
            if let text = call.getString("text") {
                try text.write(to: file, atomically: true, encoding: .utf8)
            } else if FileManager.default.fileExists(atPath: file.path) {
                try FileManager.default.removeItem(at: file)
            }
            call.resolve()
        } catch {
            call.reject(error.localizedDescription, nil, error)
        }
    }

    // MARK: - pictures and files for others

    /// The part of the page the call names, in points of CSS, which are those of the view.
    private func picture(_ call: CAPPluginCall, use: @escaping (UIImage) -> Void) {
        let part = CGRect(
            x: call.getDouble("x", 0),
            y: call.getDouble("y", 0),
            width: call.getDouble("width", 0),
            height: call.getDouble("height", 0)
        )
        DispatchQueue.main.async { [weak self] in
            guard let page = self?.webView else {
                call.reject("there is no page")
                return
            }
            let configuration = WKSnapshotConfiguration()
            configuration.rect = part
            page.takeSnapshot(with: configuration) { image, error in
                if let image {
                    use(image)
                } else {
                    call.reject(error?.localizedDescription ?? "the picture failed", nil, error)
                }
            }
        }
    }

    @objc func takeImage(_ call: CAPPluginCall) {
        picture(call) { image in
            if let png = image.pngData() {
                call.resolve(["png": png.base64EncodedString()])
            } else {
                call.reject("the picture could not be written")
            }
        }
    }

    @objc func copyImage(_ call: CAPPluginCall) {
        picture(call) { image in
            UIPasteboard.general.image = image
            call.resolve()
        }
    }

    @objc func shareFile(_ call: CAPPluginCall) {
        // The page made the name fit for a file; it must not lead out of the folder either.
        let name = (call.getString("name", "fog-chess") as NSString).lastPathComponent
        let file = FileManager.default.temporaryDirectory.appendingPathComponent(name)
        do {
            try Data(base64Encoded: call.getString("data", ""))?.write(to: file)
        } catch {
            call.reject(error.localizedDescription, nil, error)
            return
        }
        DispatchQueue.main.async { [weak self] in
            guard let screen = self?.bridge?.viewController, let view = screen.view else {
                call.reject("there is no page")
                return
            }
            let sheet = UIActivityViewController(activityItems: [file], applicationActivities: nil)
            // An iPad shows it as a bubble, which has to point at something.
            sheet.popoverPresentationController?.sourceView = view
            sheet.popoverPresentationController?.sourceRect = CGRect(x: view.bounds.midX, y: view.bounds.midY, width: 0, height: 0)
            sheet.popoverPresentationController?.permittedArrowDirections = []
            screen.present(sheet, animated: true)
            call.resolve()
        }
    }
}
