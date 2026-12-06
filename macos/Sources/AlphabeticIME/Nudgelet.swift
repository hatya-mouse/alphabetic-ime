import Foundation
import InputMethodKit
import os

@main
struct AlphabeticIME {
    static func main() {
        DebugLog.write("AlphabeticIME starting")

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
