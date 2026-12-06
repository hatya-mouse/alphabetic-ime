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
    private var isListHidden = true
    private var selectedIndex = 0
    private var candidates: [Candidate] = []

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

        // Only handle key down events without modifier keys
        if !event.modifierFlags
            .intersection([.command, .control, .option, .function])
            .isEmpty
        {
            return .ignored
        }

        switch event.keyCode {
        case UInt16(kVK_Delete):
            guard !prefix.isEmpty else {
                return .ignored
            }
            prefix.removeLast()
            return getCandidateUpdate()
        case UInt16(kVK_Escape):
            // Escape -> Hide candidate window
            let prefix = self.prefix
            reset()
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
            return .escapeAndPass(prefix)
        case UInt16(kVK_Return), UInt16(kVK_Tab):
            // Ensure that the selected index is within bounds before committing the candidate
            guard selectedIndex >= 0 && selectedIndex < candidates.count else {
                let prefix = self.prefix
                reset()
                return .escape(prefix)
            }

            // Return the selected candidate for commit
            var word = candidates[selectedIndex].word
            // Replace the prefix of the candidate with the actual prefix typed by the user
            let startIndex = word.startIndex
            let endIndex = word.index(word.startIndex, offsetBy: prefix.count)
            word.replaceSubrange(startIndex..<endIndex, with: prefix)

            // Commit with the modified word
            reset()
            return .commit(word)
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

        if isAlphanumeric {
            // Add the key to the prefix and update the candidate list
            prefix += characters
            return getCandidateUpdate()
        } else {
            // If the key is not alphanumeric, reset the prefix and hide the candidate window
            let prefix = self.prefix
            reset()
            return .escape(prefix + characters)
        }
    }

    func reset() {
        prefix = ""
        selectedIndex = 0
        candidates = []
    }

    private func getCandidateUpdate() -> InputAction {
        candidates = (try? suggester.suggest(prefix: prefix)) ?? []
        selectedIndex = 0

        if candidates.isEmpty {
            // Do not show the list when there is no candidate
            let prefix = self.prefix
            reset()
            return .escape(prefix)
        } else {
            let update = CandidateUpdate(prefix: prefix, candidates: candidates)
            return .update(update)
        }
    }
}
