import Foundation
import NudgeletSuggest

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
        let handle = nudgelet_suggester_create(&error)

        if let error {
            let message = String(cString: error)
            nudgelet_string_free(error)

            if handle == nil {
                throw NSError(
                    domain: "Nudgelet",
                    code: 1,
                    userInfo: [NSLocalizedDescriptionKey: message]
                )
            }
        }

        guard let handle else {
            throw NSError(domain: "Nudgelet", code: 2)
        }

        self.handle = handle
    }

    func suggest(
        prefix: String,
        precedingWords: [String] = []
    ) throws -> [Candidate] {
        let context = try JSONSerialization.data(
            withJSONObject: precedingWords
        )
        guard let contextJSON = String(data: context, encoding: .utf8) else {
            throw NSError(domain: "Nudgelet", code: 3)
        }

        let response = prefix.withCString { prefixPtr in
            contextJSON.withCString { contextPtr in
                nudgelet_suggester_suggest(
                    handle,
                    prefixPtr,
                    contextPtr
                )
            }
        }

        guard let response else {
            throw NSError(domain: "Nudgelet", code: 4)
        }

        defer {
            nudgelet_string_free(response)
        }

        let data = Data(bytes: response, count: strlen(response))
        let result = try JSONDecoder().decode(
            SuggestionResponse.self,
            from: data
        )

        if let error = result.error {
            throw NSError(
                domain: "Nudgelet",
                code: 5,
                userInfo: [NSLocalizedDescriptionKey: error]
            )
        }

        return result.suggestions ?? []
    }

    deinit {
        nudgelet_suggester_destroy(UnsafeMutableRawPointer(handle))
    }
}
