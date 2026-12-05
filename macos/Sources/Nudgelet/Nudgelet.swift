import Foundation
import InputMethodKit

@main
struct Nudgelet {
    static func main() {
        // Get the connection name from the Info.plist and create an IMKServer instance
        let connection = Bundle.main.infoDictionary?["InputMethodConnectionName"] as? String
        guard
            let server = IMKServer(name: connection, bundleIdentifier: Bundle.main.bundleIdentifier)
        else {
            return
        }

        // Run the application with the server instance
        withExtendedLifetime(server) {
            // NSApp: The shared application instance
            NSApplication.shared.run()
        }
    }
}
