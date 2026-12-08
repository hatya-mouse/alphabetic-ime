import InputMethodKit

struct CandidateUpdate: Sendable {
    let prefix: String
    let candidates: [Candidate]
}

enum InputAction {
    /// The input engine has ignored the event.
    case ignored
    /// The input engine has requested to commit the given string.
    case commit(String)
    /// The input engine has requested to select the specified candidate in the list.
    case select(Int)
    /// The input engine has requested to show the candidate window.
    case update(CandidateUpdate)
    /// The input engine has requested to hide the candidate window.
    /// The string is the text to be inserted into the client.
    case escape(String)
    /// The input engine has requested to hide the candidate window.
    /// The string is the text to be inserted into the client.
    /// This does not consume the event, so the client will also receive the event.
    case escapeAndPass(String)
}

final class InputEngine {
    private let suggester: RustSuggester
    private let lock = NSLock()

    private var prefix = ""
    private var isSilenced = false
    private var selectedIndex = 0
    private var candidates: [Candidate] = []

    private var precedingWords: [String] = []
    private var isSentenceStart = true

    var currentPrefix: String {
        lock.lock()
        defer { lock.unlock() }
        return prefix
    }

    init() throws {
        suggester = try RustSuggester()
    }

    func handle(event: NSEvent)
        -> InputAction
    {
        lock.lock()
        defer { lock.unlock() }

        // Pass modifier shortcuts to the client after ending the current composition
        let ignoredModifiers: NSEvent.ModifierFlags = [
            .command,
            .control,
            .option,
            .function,
        ]

        if !event.modifierFlags.intersection(ignoredModifiers).isEmpty {
            guard !prefix.isEmpty else {
                return .ignored
            }

            let prefix = self.prefix
            reset()
            clearPrecedingWords()
            isSilenced = false

            return .escapeAndPass(prefix)
        }

        switch event.keyCode {
        case UInt16(kVK_Delete):
            if prefix.isEmpty {
                return .ignored
            }

            prefix.removeLast()
            isSilenced = false
            return showCandidateAction()
        case UInt16(kVK_Escape):
            // Escape -> Hide candidate window
            if prefix.isEmpty {
                return .ignored
            }

            let prefix = self.prefix
            reset()
            clearPrecedingWords()
            isSilenced = true
            return .escape(prefix)
        case UInt16(kVK_UpArrow):
            // Up arrow -> Select previous candidate
            selectedIndex = max(0, selectedIndex - 1)
            return .select(selectedIndex)
        case UInt16(kVK_DownArrow):
            // Down arrow -> Select next candidate
            selectedIndex = min(candidates.count - 1, selectedIndex + 1)
            return .select(selectedIndex)
        case UInt16(kVK_LeftArrow), UInt16(kVK_RightArrow):
            // Ignore left and right arrow keys
            let prefix = self.prefix
            reset()
            clearPrecedingWords()
            isSilenced = true
            return .escapeAndPass(prefix)
        case UInt16(kVK_Return), UInt16(kVK_Tab):
            // If the input engine is silenced, ignore the commit action
            guard !isSilenced else {
                break
            }

            // Ensure that the selected index is within bounds before committing the candidate
            guard selectedIndex >= 0 && selectedIndex < candidates.count else {
                let prefix = self.prefix
                reset()
                clearPrecedingWords()
                return .escapeAndPass(prefix)
            }

            // Return the selected candidate for commit
            var word = candidates[selectedIndex].word
            let adjustedPrefix = zip(word, prefix).map { wordChar, prefixChar in
                prefixChar.isUppercase
                    ? wordChar.uppercased()
                    : wordChar.lowercased()
            }.joined()
            word = adjustedPrefix + word.dropFirst(prefix.count)

            // Commit with the modified word
            reset()
            precedingWords.append(word)
            isSentenceStart = false
            return .commit(word)
        case UInt16(kVK_Space):
            isSilenced = false
        default:
            // Other keys -> add to prefix or hide candidate window based on the key pressed
            break
        }

        // Ignore special function keys
        if event.specialKey != nil {
            return .ignored
        }

        // Reject modifiers, control characters and empty strings
        let characters = event.characters ?? ""
        guard !characters.isEmpty,
            characters.unicodeScalars.allSatisfy({
                !CharacterSet.controlCharacters.contains($0)
            })
        else {
            return .ignored
        }

        // Check if the key is alphanumeric (A-Z, a-z, 0-9)
        let isAlphanumeric =
            characters.range(of: "[^a-zA-Z0-9]", options: .regularExpression) == nil

        selectedIndex = 0
        if isAlphanumeric && !isSilenced {
            // Add the key to the prefix and update the candidate list
            prefix += characters
            return showCandidateAction()
        } else {
            // If the key is not alphanumeric, reset the prefix and hide the candidate window
            let prefix = self.prefix
            reset()
            if characters.rangeOfCharacter(from: CharacterSet(charactersIn: ".!?。！？")) != nil {
                clearPrecedingWords()
            } else if !prefix.isEmpty {
                precedingWords.append(prefix)
                isSentenceStart = false
            }
            return .escape(prefix + characters)
        }
    }

    func commit() -> String {
        lock.lock()
        defer { lock.unlock() }
        let prefix = self.prefix
        reset()
        if !prefix.isEmpty {
            precedingWords.append(prefix)
            isSentenceStart = false
        }
        return prefix
    }

    func reset() {
        prefix = ""
        selectedIndex = 0
        candidates = []
    }

    func clearPrecedingWords() {
        precedingWords.removeAll()
        isSentenceStart = true
    }

    private func showCandidateAction() -> InputAction {
        if prefix.isEmpty {
            return .update(CandidateUpdate(prefix: "", candidates: []))
        }

        candidates =
            (try? suggester.suggest(
                prefix: prefix,
                precedingWords: precedingWords,
                sentenceStart: isSentenceStart
            )) ?? []
        selectedIndex = 0

        let update = CandidateUpdate(prefix: prefix, candidates: candidates)
        isSilenced = false
        return .update(update)
    }
}
