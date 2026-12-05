import Foundation
import InputMethodKit

@objc(NudgeletInputController)
final class NudgeletInputController: IMKInputController, @unchecked Sendable {
    private var composition = ""
    private var suggestions: [String] = []
    private var precedingWords: [String] = []
    private var requestID = 0
    private var candidateWindow: IMKCandidates?

    override func handle(_ event: NSEvent!, client sender: Any!) -> Bool {
        guard event.type == .keyDown else { return false }

        if candidateWindowIsVisible,
           [18, 19, 20, 21, 22, 23, 25, 26, 28, 123, 124, 125, 126]
            .contains(Int(event.keyCode))
        {
            return false
        }

        switch event.keyCode {
        case 51:
            guard !composition.isEmpty else { return false }
            composition.removeLast()
            refreshComposition()
            requestSuggestions()
            return true
        case 48:
            guard !composition.isEmpty else { return false }
            commit(suggestions.first ?? composition, trailingSpace: false)
            return true
        case 49:
            guard !composition.isEmpty else { return false }
            commit(composition, trailingSpace: true)
            return true
        case 53:
            guard !composition.isEmpty else { return false }
            commit(composition, trailingSpace: false)
            return true
        case 36, 76:
            guard !composition.isEmpty else { return false }
            commit(suggestions.first ?? composition, trailingSpace: false)
            return true
        default:
            break
        }

        let disallowedModifiers: NSEvent.ModifierFlags = [.command, .control, .option, .function]
        guard event.modifierFlags.intersection(disallowedModifiers).isEmpty,
              let characters = event.characters,
              !characters.isEmpty
        else {
            guard !composition.isEmpty else { return false }
            commit(composition, trailingSpace: false)
            return false
        }

        if characters.unicodeScalars.allSatisfy({ CharacterSet.letters.contains($0) }) {
            ensureCandidateWindow()
            composition += characters
            refreshComposition()
            requestSuggestions()
            return true
        }

        guard !composition.isEmpty else { return false }
        commit(composition, trailingSpace: false)
        return false
    }

    override func composedString(_ sender: Any!) -> Any! {
        composition as NSString
    }

    override func commitComposition(_ sender: Any!) {
        guard !composition.isEmpty else { return }
        commit(composition, trailingSpace: false)
    }

    override func candidateSelected(_ candidateString: NSAttributedString!) {
        let candidate = candidateString.string
        guard suggestions.contains(candidate) else { return }
        commit(candidate, trailingSpace: false)
    }

    override func deactivateServer(_ sender: Any!) {
        if !composition.isEmpty {
            commit(composition, trailingSpace: false)
        }
        hideCandidateWindow()
        super.deactivateServer(sender)
    }

    private func refreshComposition() {
        requestID += 1
        suggestions = []
        hideCandidateWindow()
        updateComposition()
    }

    private func ensureCandidateWindow() {
        onMainActor {
            guard candidateWindow == nil else { return }
            guard let window = IMKCandidates(
                server: server(),
                panelType: kIMKSingleRowSteppingCandidatePanel
            ) else {
                NSLog("Nudgelet could not create the candidate window")
                return
            }
            window.setAttributes([IMKCandidatesSendServerKeyEventFirst as String: true])
            candidateWindow = window
        }
    }

    private func hideCandidateWindow() {
        onMainActor {
            candidateWindow?.hide()
        }
    }

    private var candidateWindowIsVisible: Bool {
        onMainActor {
            candidateWindow?.isVisible() ?? false
        }
    }

    private func onMainActor<T: Sendable>(_ action: @MainActor () -> T) -> T {
        if Thread.isMainThread {
            return MainActor.assumeIsolated(action)
        }
        return DispatchQueue.main.sync {
            MainActor.assumeIsolated(action)
        }
    }

    private func requestSuggestions() {
        guard composition.count >= 2 else { return }

        let currentRequestID = requestID
        let prefix = composition.lowercased()
        let context = precedingWords
        DispatchQueue.global(qos: .userInitiated).async { [weak self] in
            do {
                let results = try RustSuggestionClient.shared.suggest(
                    prefix: prefix,
                    precedingWords: context
                )
                DispatchQueue.main.async {
                    guard let self,
                          self.requestID == currentRequestID,
                          !self.composition.isEmpty
                    else { return }
                    self.suggestions = results.map(self.matchTypedCase)
                    guard !self.suggestions.isEmpty else { return }
                    self.candidateWindow?.setCandidateData(self.suggestions)
                    self.candidateWindow?.show(kIMKLocateCandidatesBelowHint)
                }
            } catch {
                NSLog("Nudgelet suggestion request failed: %@", String(describing: error))
            }
        }
    }

    private func matchTypedCase(_ word: String) -> String {
        if composition.allSatisfy({ !$0.isLetter || $0.isUppercase }) {
            return word.uppercased()
        }
        guard composition.first?.isUppercase == true, let first = word.first else {
            return word
        }
        return first.uppercased() + word.dropFirst()
    }

    private func commit(_ text: String, trailingSpace: Bool) {
        hideCandidateWindow()
        client().insertText(
            text + (trailingSpace ? " " : ""),
            replacementRange: NSRange(location: NSNotFound, length: 0)
        )
        let contextWord = text.trimmingCharacters(
            in: .whitespacesAndNewlines.union(.punctuationCharacters)
        )
        if !contextWord.isEmpty {
            precedingWords.append(contextWord)
        }
        if precedingWords.count > 8 {
            precedingWords.removeFirst(precedingWords.count - 8)
        }
        composition = ""
        suggestions = []
        requestID += 1
    }
}
