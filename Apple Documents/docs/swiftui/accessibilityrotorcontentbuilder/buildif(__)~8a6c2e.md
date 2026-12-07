---
title: "buildIf(_:)"
path: /documentation/swiftui/accessibilityrotorcontentbuilder/buildif(_:)
url: https://developer.apple.com/documentation/swiftui/accessibilityrotorcontentbuilder/buildif(_:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# buildIf(_:)

*Type Method*

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@export(implementation) static func buildIf<Content>(_ content: Content?) -> some AccessibilityRotorContent where Content : AccessibilityRotorContent

```

## See Also

### Building navigation content

- [`buildBlock(_:)`](buildblock(__)~3ad7cd.md)
- [`buildExpression(_:)`](buildexpression(__)~e4634c.md) — Builds an expression within the builder.
