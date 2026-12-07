---
title: "buildBlock(_:)"
path: /documentation/swiftui/accessibilityrotorcontentbuilder/buildblock(_:)
url: https://developer.apple.com/documentation/swiftui/accessibilityrotorcontentbuilder/buildblock(_:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# buildBlock(_:)

*Type Method*

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@export(implementation) static func buildBlock<Content>(_ content: Content) -> some AccessibilityRotorContent where Content : AccessibilityRotorContent

```

## See Also

### Building navigation content

- [`buildIf(_:)`](buildif(__)~8a6c2e.md)
- [`buildExpression(_:)`](buildexpression(__)~e4634c.md) — Builds an expression within the builder.
