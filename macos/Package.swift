// swift-tools-version: 6.4
// The swift-tools-version declares the minimum version of Swift required to build this package.

import PackageDescription

let package = Package(
    name: "Nudgelet",
    targets: [
        // Targets are the basic building blocks of a package, defining a module or a test suite.
        // Targets can depend on other targets in this package and products from dependencies.
        .target(name: "NudgeletSuggest", publicHeadersPath: "include"),
        .executableTarget(
            name: "Nudgelet",
            dependencies: ["NudgeletSuggest"],
            exclude: ["../../Resources/Info.plist"],
            swiftSettings: [
                .enableUpcomingFeature("ApproachableConcurrency")
            ],
            linkerSettings: [
                .unsafeFlags([
                    "-Xlinker", "-sectcreate",
                    "-Xlinker", "__TEXT",
                    "-Xlinker", "__info_plist",
                    "-Xlinker", "Resources/Info.plist",
                    "-LLibs",
                ]),
                .linkedLibrary("nudgelet_suggest"),
            ]
        ),
        .testTarget(
            name: "NudgeletTests",
            dependencies: ["Nudgelet"],
            swiftSettings: [
                .enableUpcomingFeature("ApproachableConcurrency")
            ],
        ),
    ],
)
