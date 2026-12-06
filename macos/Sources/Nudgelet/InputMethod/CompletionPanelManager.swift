import AppKit

@MainActor
final class CompletionPanelManager {
    static let shared = CompletionPanelManager()

    private var panel: CompletionPanel?

    private init() {}

    func show(candidates: [Candidate], at anchor: CGRect) {
        guard !candidates.isEmpty else {
            hide()
            return
        }

        if panel == nil {
            panel = CompletionPanel(selection: { index in
                NSLog("Selected candidate: %d", index)
            })
        }

        panel?.show(candidates: candidates, at: anchor)
    }

    func hide() {
        panel?.hide()
    }
}
