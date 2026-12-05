import Darwin
import Foundation

final class RustSuggestionClient: @unchecked Sendable {
    private typealias CreateFunction =
        @convention(c) (UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>?) -> UnsafeMutableRawPointer?
    private typealias DestroyFunction = @convention(c) (UnsafeMutableRawPointer?) -> Void
    private typealias SuggestFunction =
        @convention(c) (UnsafeMutableRawPointer?, UnsafePointer<CChar>?, UnsafePointer<CChar>?) -> UnsafeMutablePointer<CChar>?
    private typealias FreeStringFunction = @convention(c) (UnsafeMutablePointer<CChar>?) -> Void

    static let shared = RustSuggestionClient()

    private let lock = NSLock()
    private var library: UnsafeMutableRawPointer?
    private var suggester: UnsafeMutableRawPointer?
    private var destroyFunction: DestroyFunction?
    private var suggestFunction: SuggestFunction?
    private var freeStringFunction: FreeStringFunction?

    deinit {
        if let suggester, let destroyFunction {
            destroyFunction(suggester)
        }
        if let library {
            dlclose(library)
        }
    }

    func suggest(prefix: String, precedingWords: [String]) throws -> [String] {
        lock.lock()
        defer { lock.unlock() }

        try loadLibraryIfNeeded()
        guard let suggester, let suggestFunction, let freeStringFunction else {
            throw SuggestionError.libraryNotInitialized
        }

        let contextData = try JSONSerialization.data(withJSONObject: precedingWords)
        guard let context = String(data: contextData, encoding: .utf8) else {
            throw SuggestionError.invalidContext
        }
        guard let response = prefix.withCString({ prefixPointer in
            context.withCString { contextPointer in
                suggestFunction(suggester, prefixPointer, contextPointer)
            }
        }) else {
            throw SuggestionError.rustCallFailed
        }
        defer { freeStringFunction(response) }

        let data = Data(String(cString: response).utf8)
        let object = try JSONSerialization.jsonObject(with: data)
        guard let dictionary = object as? [String: Any] else {
            throw SuggestionError.invalidResponse
        }
        if let message = dictionary["error"] as? String {
            throw SuggestionError.server(message)
        }
        guard let values = dictionary["suggestions"] as? [[String: Any]] else {
            throw SuggestionError.invalidResponse
        }
        return try values.map {
            guard let word = $0["word"] as? String else {
                throw SuggestionError.invalidResponse
            }
            return word
        }
    }

    private func loadLibraryIfNeeded() throws {
        guard suggester == nil else { return }

        let url = try libraryURL()
        guard let library = dlopen(url.path, RTLD_NOW | RTLD_LOCAL) else {
            throw SuggestionError.libraryLoad(Self.dynamicLoaderError())
        }

        guard let createSymbol = dlsym(library, "nudgelet_suggester_create"),
              let destroySymbol = dlsym(library, "nudgelet_suggester_destroy"),
              let suggestSymbol = dlsym(library, "nudgelet_suggester_suggest"),
              let freeStringSymbol = dlsym(library, "nudgelet_string_free")
        else {
            let message = Self.dynamicLoaderError()
            dlclose(library)
            throw SuggestionError.missingSymbol(message)
        }

        let create = unsafeBitCast(createSymbol, to: CreateFunction.self)
        let destroy = unsafeBitCast(destroySymbol, to: DestroyFunction.self)
        let suggest = unsafeBitCast(suggestSymbol, to: SuggestFunction.self)
        let freeString = unsafeBitCast(freeStringSymbol, to: FreeStringFunction.self)
        var error: UnsafeMutablePointer<CChar>?
        guard let suggester = create(&error) else {
            let message = error.map { String(cString: $0) } ?? "unknown initialization error"
            freeString(error)
            dlclose(library)
            throw SuggestionError.initialization(message)
        }

        self.library = library
        self.suggester = suggester
        destroyFunction = destroy
        suggestFunction = suggest
        freeStringFunction = freeString
    }

    private func libraryURL() throws -> URL {
        if let path = ProcessInfo.processInfo.environment["NUDGELET_SUGGEST_LIBRARY"] {
            let url = URL(fileURLWithPath: path)
            guard FileManager.default.fileExists(atPath: url.path) else {
                throw SuggestionError.libraryNotFound(path)
            }
            return url
        }

        let root = try repositoryRoot()
        let debugLibrary = root.appendingPathComponent("core/target/debug/libsuggest.dylib")
        let releaseLibrary = root.appendingPathComponent("core/target/release/libsuggest.dylib")
        if FileManager.default.fileExists(atPath: debugLibrary.path) {
            return debugLibrary
        }
        if FileManager.default.fileExists(atPath: releaseLibrary.path) {
            return releaseLibrary
        }

        try buildLibrary(at: root)
        guard FileManager.default.fileExists(atPath: debugLibrary.path) else {
            throw SuggestionError.libraryNotFound(debugLibrary.path)
        }
        return debugLibrary
    }

    private func buildLibrary(at root: URL) throws {
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/env")
        process.arguments = [
            "cargo",
            "build",
            "--manifest-path",
            root.appendingPathComponent("core/Cargo.toml").path,
            "--package",
            "suggest",
        ]
        process.currentDirectoryURL = root
        process.standardOutput = FileHandle.standardError
        process.standardError = FileHandle.standardError
        try process.run()
        process.waitUntilExit()
        guard process.terminationStatus == 0 else {
            throw SuggestionError.buildFailed(process.terminationStatus)
        }
    }

    private func repositoryRoot() throws -> URL {
        if let root = ProcessInfo.processInfo.environment["NUDGELET_REPOSITORY_ROOT"] {
            return URL(fileURLWithPath: root, isDirectory: true)
        }

        var directory = URL(
            fileURLWithPath: FileManager.default.currentDirectoryPath,
            isDirectory: true
        )
        for _ in 0..<12 {
            if FileManager.default.fileExists(
                atPath: directory.appendingPathComponent("core/Cargo.toml").path
            ) {
                return directory
            }
            directory.deleteLastPathComponent()
        }
        throw SuggestionError.repositoryNotFound
    }

    private static func dynamicLoaderError() -> String {
        guard let error = dlerror() else { return "unknown dynamic loader error" }
        return String(cString: error)
    }
}

private enum SuggestionError: LocalizedError {
    case buildFailed(Int32)
    case initialization(String)
    case invalidContext
    case invalidResponse
    case libraryLoad(String)
    case libraryNotFound(String)
    case libraryNotInitialized
    case missingSymbol(String)
    case repositoryNotFound
    case rustCallFailed
    case server(String)

    var errorDescription: String? {
        switch self {
        case .buildFailed(let status):
            "Cargo failed to build the Rust suggester (exit status \(status))"
        case .initialization(let message):
            "Rust suggester initialization failed: \(message)"
        case .invalidContext:
            "Could not encode preceding words for the Rust suggester"
        case .invalidResponse:
            "Rust suggester returned an invalid response"
        case .libraryLoad(let message):
            "Could not load the Rust suggester library: \(message)"
        case .libraryNotFound(let path):
            "Rust suggester library not found at \(path)"
        case .libraryNotInitialized:
            "Rust suggester library is not initialized"
        case .missingSymbol(let message):
            "Rust suggester library is missing an exported function: \(message)"
        case .repositoryNotFound:
            "Could not locate the repository; set NUDGELET_REPOSITORY_ROOT"
        case .rustCallFailed:
            "Rust suggester call failed"
        case .server(let message):
            "Rust suggester error: \(message)"
        }
    }
}
