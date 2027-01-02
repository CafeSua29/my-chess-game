import Capacitor
import SwiftUI

/// The page of the game, with the plugin it needs from this app.
class GameViewController: CAPBridgeViewController {
    override func capacitorDidLoad() {
        bridge?.registerPluginInstance(FogChessPlugin())
    }
}

struct CapacitorView: UIViewControllerRepresentable {
    func makeUIViewController(context: Context) -> GameViewController {
        GameViewController()
    }

    func updateUIViewController(_ page: GameViewController, context: Context) {}
}
