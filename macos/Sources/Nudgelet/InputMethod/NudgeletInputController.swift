import AppKit
import Carbon
import InputMethodKit

@objc(NudgeletInputController)
final class NudgeletInputController: IMKInputController {
    private var engine: InputEngine?

    override init!(
        server: IMKServer!,
        delegate: Any!,
        client inputClient: Any!
    ) {
        super.init(
            server: server,
            delegate: delegate,
            client: inputClient
        )

        do {
            engine = try InputEngine()
        } catch {
            NSLog("Failed to initialize InputEngine: %@", "\(error)")
        }
    }

    override func recognizedEvents(_ sender: Any!) -> Int {
        Int(NSEvent.EventTypeMask.keyDown.rawValue)
    }

    override func handle(
        _ event: NSEvent!,
        client sender: Any!
    ) -> Bool {
        guard let event,
            let engine
        else {
            return false
        }

        // Command / Control / Option は通常のショートカットとして扱う
        if !event.modifierFlags
            .intersection([.command, .control, .option])
            .isEmpty
        {
            return false
        }

        let isBackspace = event.keyCode == UInt16(kVK_Delete)

        guard isBackspace || event.characters != nil else {
            return false
        }

        let action = engine.handle(
            character: event.characters ?? "",
            isBackspace: isBackspace
        )

        switch action {
        case .ignored:
            return false

        case .cleared:
            if let client = sender as? IMKTextInput {
                client.setMarkedText(
                    "",
                    selectionRange: NSRange(location: 0, length: 0),
                    replacementRange: NSRange(
                        location: NSNotFound,
                        length: 0
                    )
                )
            }

            Task { @MainActor in
                CompletionPanelManager.shared.hide()
            }

            return true

        case .updated(let update):
            if let client = sender as? IMKTextInput {
                client.setMarkedText(
                    update.prefix,
                    selectionRange: NSRange(
                        location: update.prefix.utf16.count,
                        length: 0
                    ),
                    replacementRange: NSRange(
                        location: NSNotFound,
                        length: 0
                    )
                )

                var anchor = NSRect.zero
                _ = client.attributes(
                    forCharacterIndex: 0,
                    lineHeightRectangle: &anchor
                )

                // Sendable な値だけを MainActor に渡す
                let candidates = update.candidates
                let x = anchor.origin.x
                let y = anchor.origin.y
                let width = anchor.size.width
                let height = anchor.size.height

                Task { @MainActor in
                    CompletionPanelManager.shared.show(
                        candidates: candidates,
                        at: NSRect(
                            x: x,
                            y: y,
                            width: width,
                            height: height
                        )
                    )
                }
            }

            return true
        }
    }

    override func deactivateServer(_ sender: Any!) {
        engine?.reset()

        Task { @MainActor in
            CompletionPanelManager.shared.hide()
        }

        super.deactivateServer(sender)
    }
}
