import InputMethodKit

@MainActor
final class CandidateWindow {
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
