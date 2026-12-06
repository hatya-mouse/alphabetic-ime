// swift-tools-version: 6.4
// The swift-tools-version declares the minimum version of Swift required to build this package.

import PackageDescription

let package = Package(
    name: "AlphabeticIME",
    targets: [
        // Targets are the basic building blocks of a package, defining a module or a test suite.
        // Targets can depend on other targets in this package and products from dependencies.
        .systemLibrary(name: "AlphabeticIMESuggest"),
        .executableTarget(
            name: "AlphabeticIME",
            dependencies: ["AlphabeticIMESuggest"],
            swiftSettings: [
                .enableUpcomingFeature("ApproachableConcurrency")
            ],
            linkerSettings: [
                .unsafeFlags([
                    "-Xlinker", "-sectcreate",
                    "-Xlinker", "__TEXT",
                    "-Xlinker", "__info_plist",
                    "-Xlinker", "Info.plist",
                    "-LLibs",
                ]),
                .linkedLibrary("alphabetic_ime_suggest"),
            ]
        ),
        .testTarget(
            name: "AlphabeticIMETests",
            dependencies: ["AlphabeticIME"],
            swiftSettings: [
                .enableUpcomingFeature("ApproachableConcurrency")
            ],
        ),
    ],
)
