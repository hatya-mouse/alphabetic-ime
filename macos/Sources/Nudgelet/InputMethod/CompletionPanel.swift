import AppKit
import SwiftUI

let candidateHeight: CGFloat = 30

// MARK: Model

struct Candidate: Decodable {
    let word: String
    let score: Double
}

@MainActor
final class CandidateModel: ObservableObject {
    @Published var candidates = [Candidate]()

    var choose: (Int) -> Void = { _ in }
}

// MARK: Candidate List

struct CandidateListView: View {
    @ObservedObject var model: CandidateModel

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            ForEach(Array(model.candidates.enumerated()), id: \.offset) { index, candidate in
                Text(candidate.word)
                    .font(.system(size: 15))
                    .lineLimit(1)
                    .padding(.horizontal, 12)
                    .frame(height: candidateHeight)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .contentShape(Rectangle())
                    .onTapGesture {
                        model.choose(index)
                    }
            }
        }
        .padding(4)
        .background(Color(nsColor: .windowBackgroundColor))
        .clipShape(RoundedRectangle(cornerSize: CGSize(width: 8, height: 8)))
    }
}

final class CandidateHostingView: NSHostingView<CandidateListView> {
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool {
        true
    }
}

// MARK: Completion Panel

@MainActor
final class CompletionPanel: NSPanel {
    private let model = CandidateModel()

    override var canBecomeKey: Bool { false }
    override var canBecomeMain: Bool { false }

    init(selection: @escaping (Int) -> Void) {
        super.init(
            contentRect: .zero,
            styleMask: [.borderless, .nonactivatingPanel],
            backing: .buffered,
            defer: true
        )

        level = .statusBar
        collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .transient]

        hidesOnDeactivate = true
        isReleasedWhenClosed = false
        isOpaque = false
        backgroundColor = .clear
        hasShadow = true

        model.choose = selection

        contentView = CandidateHostingView(rootView: CandidateListView(model: model))
    }

    /// Displays candidates near the input position.
    func show(candidates: [Candidate], at anchor: CGRect) {
        guard !candidates.isEmpty,
            let screen = NSScreen.screens.first(where: { element in
                element.frame.contains(NSPoint(x: anchor.midX, y: anchor.midY))
            })
        else {
            hide()
            return
        }

        model.candidates = candidates

        let font = NSFont.systemFont(ofSize: 15)
        let textWidth =
            candidates.map { candidate in
                (candidate.word as NSString).size(
                    withAttributes: [.font: font]
                ).width
            }.max() ?? 0

        // Calculate the width and height of the panel based on the candidates and their text width
        let width = min(440, max(140, ceil(textWidth) + 48))
        let height = CGFloat(candidates.count) * candidateHeight + 8

        // Calculate the position of the panel based on the anchor and screen bounds
        let visible = screen.visibleFrame
        let x = max(
            visible.minX,
            min(anchor.minX, visible.maxX - width)
        )
        var y = anchor.minY - 4 - height

        // If the panel would be off the top of the screen, position it below the anchor instead
        if y < visible.minY {
            y = anchor.maxY + 4
        }

        y = max(visible.minY, min(y, visible.maxY - height))

        setFrame(
            NSRect(x: x, y: y, width: width, height: height),
            display: true
        )

        orderFrontRegardless()
    }

    func hide() {
        orderOut(nil)
    }
}
