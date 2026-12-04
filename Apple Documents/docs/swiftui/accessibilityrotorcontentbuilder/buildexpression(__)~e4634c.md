---
title: "buildExpression(_:)"
path: /documentation/swiftui/accessibilityrotorcontentbuilder/buildexpression(_:)
url: https://developer.apple.com/documentation/swiftui/accessibilityrotorcontentbuilder/buildexpression(_:)
kind: method
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# buildExpression(_:)

*Type Method*

Builds an expression within the builder.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@export(implementation) static func buildExpression<Content>(_ content: Content) -> Content where Content : AccessibilityRotorContent
```

## See Also

### Building navigation content

- [`buildBlock(_:)`](buildblock(__)~3ad7cd.md)
- [`buildIf(_:)`](buildif(__)~8a6c2e.md)
