import AppKit
import Carbon
import InputMethodKit

@MainActor
private final class CandidateWindow {
    private let candidates: IMKCandidates

    init(server: IMKServer) {
        candidates = IMKCandidates(
            server: server,
            panelType: kIMKSingleColumnScrollingCandidatePanel
        )
        candidates.setAttributes([
            IMKCandidatesSendServerKeyEventFirst: true
        ])
    }

    func show(_ words: [String]) {
        guard !words.isEmpty else {
            hide()
            return
        }

        candidates.setCandidateData(words)
        candidates.show(kIMKLocateCandidatesBelowHint)
    }

    func hide() {
        candidates.hide()
    }
}

@objc(NudgeletInputController)
final class NudgeletInputController: IMKInputController {
    private var engine: InputEngine?
    private var candidateWindow: CandidateWindow?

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

        // The controller is created on InputMethodKit's main event thread.
        nonisolated(unsafe) let inputServer = server!
        let candidateWindow = MainActor.assumeIsolated {
            CandidateWindow(server: inputServer)
        }
        self.candidateWindow = candidateWindow

        DebugLog.write("[Nudgelet] InputController initialized")

        do {
            engine = try InputEngine()
            DebugLog.write("[Nudgelet] InputEngine initialized")
        } catch {
            DebugLog.write("[Nudgelet] InputEngine initialization failed: \(error)")
        }
    }

    override func recognizedEvents(_ sender: Any!) -> Int {
        Int(NSEvent.EventTypeMask.keyDown.rawValue)
    }

    override func handle(
        _ event: NSEvent!,
        client sender: Any!
    ) -> Bool {
        DebugLog.write("[Nudgelet] handle called: keyCode=%d \(event.keyCode)")

        guard let event,
            let engine
        else {
            return false
        }

        if !event.modifierFlags
            .intersection([.command, .control, .option])
            .isEmpty
        {
            return false
        }

        guard event.keyCode == UInt16(kVK_Delete) || event.characters != nil else {
            return false
        }

        if event.keyCode == UInt16(kVK_Space) {
            guard let client = sender as? IMKTextInput else {
                return false
            }

            let text = engine.currentPrefix

            client.insertText(
                text,
                replacementRange: NSRange(
                    location: NSNotFound,
                    length: 0
                )
            )

            engine.reset()

            let window = self.candidateWindow
            MainActor.assumeIsolated {
                window?.hide()
            }

            return true
        }

        let action = engine.handle(
            character: event.characters ?? "",
            isBackspace: event.keyCode == UInt16(kVK_Delete)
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

            let window = self.candidateWindow
            MainActor.assumeIsolated {
                window?.hide()
            }

            return true

        case .updated(let update):
            DebugLog.write(
                "[Nudgelet] updated: prefixLength=\(update.prefix.count), candidates=\(update.candidates.count)",
            )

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

                let window = self.candidateWindow
                MainActor.assumeIsolated {
                    window?.show(update.candidates.map(\.word))
                }
            }

            return true
        }
    }

    override func deactivateServer(_ sender: Any!) {
        engine?.reset()

        let window = self.candidateWindow
        MainActor.assumeIsolated {
            window?.hide()
        }

        super.deactivateServer(sender)
    }

    override func candidateSelected(_ candidateString: NSAttributedString!) {
        guard let candidateString,
            let client = client()
        else {
            return
        }

        client.insertText(
            candidateString.string,
            replacementRange: NSRange(
                location: NSNotFound,
                length: 0
            )
        )

        engine?.reset()

        let window = self.candidateWindow
        MainActor.assumeIsolated {
            window?.hide()
        }
    }
}
