import Foundation
import InputMethodKit
import os

@main
struct Nudgelet {
    static func main() {
        DebugLog.write("Nudgelet starting")

        let connection =
            Bundle.main.infoDictionary?[
                "InputMethodConnectionName"
            ] as? String

        DebugLog.write("Connection name: \(connection ?? "nil")")

        guard
            let server = IMKServer(
                name: connection,
                bundleIdentifier: Bundle.main.bundleIdentifier
            )
        else {
            DebugLog.write("Failed to create IMKServer")
            return
        }

        DebugLog.write("IMKServer created")

        withExtendedLifetime(server) {
            DebugLog.write("Starting NSApplication")
            NSApplication.shared.run()
        }
    }
}
