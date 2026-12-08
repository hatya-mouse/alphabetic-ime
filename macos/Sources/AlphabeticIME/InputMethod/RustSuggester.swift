import AlphabeticIMESuggest
import Foundation

struct Candidate: Decodable, Sendable {
    let word: String
    let score: Double
}

private struct SuggestionResponse: Decodable {
    let suggestions: [Candidate]?
    let error: String?
}

final class RustSuggester {
    private let handle: UnsafeMutableRawPointer?

    init() throws {
        var error: UnsafeMutablePointer<CChar>?
        let handle = alphabetic_ime_suggester_create(&error)

        if let error {
            let message = String(cString: error)
            alphabetic_ime_string_free(error)

            if handle == nil {
                throw NSError(
                    domain: "Alphabetic IME",
                    code: 1,
                    userInfo: [NSLocalizedDescriptionKey: message]
                )
            }
        }

        guard let handle else {
            throw NSError(domain: "Alphabetic IME", code: 2)
        }

        self.handle = handle
    }

    func suggest(
        prefix: String,
        precedingWords: [String] = [],
        sentenceStart: Bool = true
    ) throws -> [Candidate] {
        let context = try JSONSerialization.data(
            withJSONObject: [
                "precedingWords": precedingWords,
                "sentenceStart": sentenceStart,
            ]
        )
        guard let contextJSON = String(data: context, encoding: .utf8) else {
            throw NSError(domain: "Alphabetic IME", code: 3)
        }

        let response = prefix.withCString { prefixPtr in
            contextJSON.withCString { contextPtr in
                alphabetic_ime_suggester_suggest(
                    handle,
                    prefixPtr,
                    contextPtr,
                    9
                )
            }
        }

        guard let response else {
            throw NSError(domain: "Alphabetic IME", code: 4)
        }

        defer {
            alphabetic_ime_string_free(response)
        }

        let data = Data(bytes: response, count: strlen(response))
        let result = try JSONDecoder().decode(
            SuggestionResponse.self,
            from: data
        )

        if let error = result.error {
            throw NSError(
                domain: "Alphabetic IME",
                code: 5,
                userInfo: [NSLocalizedDescriptionKey: error]
            )
        }

        return result.suggestions ?? []
    }

    deinit {
        alphabetic_ime_suggester_destroy(UnsafeMutableRawPointer(handle))
    }
}
