import Foundation

struct InputUpdate: Sendable {
    let prefix: String
    let candidates: [Candidate]
}

enum InputAction: Sendable {
    case ignored
    case cleared
    case updated(InputUpdate)
}

final class InputEngine {
    private let suggester: RustSuggester
    private let lock = NSLock()
    private var prefix = ""

    var currentPrefix: String {
        lock.lock()
        defer { lock.unlock() }
        return prefix
    }

    init() throws {
        suggester = try RustSuggester()
    }

    func handle(character: String, isBackspace: Bool) -> InputAction {
        lock.lock()
        defer { lock.unlock() }

        if isBackspace {
            guard !prefix.isEmpty else {
                return .ignored
            }

            prefix.removeLast()

            guard !prefix.isEmpty else {
                return .cleared
            }
        } else {
            guard !character.isEmpty,
                character.unicodeScalars.allSatisfy({
                    (65...90).contains(Int($0.value))
                        || (97...122).contains(Int($0.value))
                })
            else {
                return .ignored
            }

            prefix += character.lowercased()
        }

        do {
            let candidates = try suggester.suggest(prefix: prefix)
            return .updated(
                InputUpdate(
                    prefix: prefix,
                    candidates: candidates
                )
            )
        } catch {
            DebugLog.write("Suggestion failed: \(error)")
            return .updated(
                InputUpdate(prefix: prefix, candidates: [])
            )
        }
    }

    func reset() {
        lock.lock()
        defer { lock.unlock() }
        prefix = ""
    }
}
