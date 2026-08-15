// swift-tools-version:5.9
// Swift package for the text-processing-rs UniFFI bindings, distributed over
// git (SPM authenticates through the user's normal git credentials). The
// binary is a committed XCFramework of *dynamic* frameworks, refreshed on each
// release by running scripts/build_apple.sh, so installing compiles no Rust
// and needs no release assets.
import PackageDescription

let package = Package(
    name: "TextProcessing",
    platforms: [
        .iOS(.v13),
        .macOS(.v11),
    ],
    products: [
        .library(name: "TextProcessing", targets: ["TextProcessing"])
    ],
    targets: [
        // Low-level Rust FFI module (`import TextProcessingFFI` happens inside
        // the generated wrapper).
        .binaryTarget(name: "TextProcessingFFI", path: "apple/TextProcessing.xcframework"),
        // Generated UniFFI wrapper — the API users actually import.
        .target(
            name: "TextProcessing",
            dependencies: ["TextProcessingFFI"],
            path: "apple/Sources/TextProcessing"
        ),
    ]
)
