---
title: "buildExpression(_:)"
path: /documentation/swiftui/commandsbuilder/buildexpression(_:)
url: https://developer.apple.com/documentation/swiftui/commandsbuilder/buildexpression(_:)
kind: method
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# buildExpression(_:)

*Type Method*

Builds an expression within the builder.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
@export(implementation) static func buildExpression<Content>(_ content: Content) -> Content where Content : Commands
```

## See Also

### Building conditionally

- [`buildEither(first:)`](buildeither(first_)~ccb979.md) — Produces content for a conditional statement in a multi-statement closure when the condition is true.
- [`buildEither(second:)`](buildeither(second_)~3dd8df.md) — Produces content for a conditional statement in a multi-statement closure when the condition is false.
- [`buildIf(_:)`](buildif(__)~8a6c2e.md) — Produces an optional widget for conditional statements in multi-statement closures that’s only visible when the condition evaluates to true.
- [`buildLimitedAvailability(_:)`](buildlimitedavailability(__)~d61a01.md) — Processes commands for a conditional compiler-control statement that performs an availability check.
