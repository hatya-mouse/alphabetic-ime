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

    func select(_ index: Int) {
        candidates.selectCandidate(
            withIdentifier: candidates.candidateIdentifier(atLineNumber: index))
    }

    func hide() {
        candidates.hide()
    }
}

@objc(AlphabeticIMEInputController)
final class AlphabticIMEInputController: IMKInputController {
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

        DebugLog.write("InputController initialized")

        do {
            engine = try InputEngine()
            DebugLog.write("InputEngine initialized")
        } catch {
            DebugLog.write("InputEngine initialization failed: \(error)")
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
            let engine,
            let client = sender as? IMKTextInput
        else {
            return false
        }

        let action = engine.handle(event: event)

        switch action {
        case .ignored:
            return false
        case .commit(let text):
            client.insertText(
                text, replacementRange: NSRange(location: NSNotFound, length: 0))
            return true
        case .select(let index):
            if let window = self.candidateWindow {
                MainActor.assumeIsolated {
                    window.select(index)
                }
            }
            return true
        case .update(let update):
            client.setMarkedText(
                update.prefix,
                selectionRange: NSRange(location: update.prefix.utf16.count, length: 0),
                replacementRange: NSRange(location: NSNotFound, length: 0))

            if let window = self.candidateWindow {
                MainActor.assumeIsolated {
                    if update.candidates.isEmpty {
                        window.hide()
                    } else {
                        window.show(update.candidates.map { candidate in candidate.word })
                    }
                }
            }
            return true
        case .escape(let text):
            client.insertText(
                text,
                replacementRange: NSRange(location: NSNotFound, length: 0))
            if let window = self.candidateWindow {
                MainActor.assumeIsolated {
                    window.hide()
                }
            }
            return true
        case .escapeAndPass(let text):
            client.insertText(
                text,
                replacementRange: NSRange(location: NSNotFound, length: 0))
            if let window = self.candidateWindow {
                MainActor.assumeIsolated {
                    window.hide()
                }
            }
            return false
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

    override func commitComposition(_ sender: Any!) {
        guard let client = sender as? IMKTextInput else {
            return
        }

        // Commit the current composition and insert the text into the client
        let text = engine?.commit()
        client.insertText(
            text,
            replacementRange: NSRange(location: NSNotFound, length: 0))
        if let window = self.candidateWindow {
            MainActor.assumeIsolated {
                window.hide()
            }
        }
    }
}
