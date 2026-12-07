---
title: "buildLimitedAvailability(_:)"
path: /documentation/swiftui/commandsbuilder/buildlimitedavailability(_:)
url: https://developer.apple.com/documentation/swiftui/commandsbuilder/buildlimitedavailability(_:)
kind: method
module: SwiftUI
platforms: "iOS 17.5+, iPadOS 17.5+, Mac Catalyst 17.5+, macOS 14.5+, visionOS 1.0+"
---

# buildLimitedAvailability(_:)

*Type Method*

Processes commands for a conditional compiler-control statement that performs an availability check.

**Availability:** iOS 17.5+, iPadOS 17.5+, Mac Catalyst 17.5+, macOS 14.5+, visionOS 1.0+

```swift
@export(implementation) static func buildLimitedAvailability(_ content: any Commands) -> some Commands

```

## See Also

### Building conditionally

- [`buildEither(first:)`](buildeither(first_)~ccb979.md) — Produces content for a conditional statement in a multi-statement closure when the condition is true.
- [`buildEither(second:)`](buildeither(second_)~3dd8df.md) — Produces content for a conditional statement in a multi-statement closure when the condition is false.
- [`buildIf(_:)`](buildif(__)~8a6c2e.md) — Produces an optional widget for conditional statements in multi-statement closures that’s only visible when the condition evaluates to true.
- [`buildExpression(_:)`](buildexpression(__)~e4634c.md) — Builds an expression within the builder.
