---
title: "buildIf(_:)"
path: /documentation/swiftui/commandsbuilder/buildif(_:)
url: https://developer.apple.com/documentation/swiftui/commandsbuilder/buildif(_:)
kind: method
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# buildIf(_:)

*Type Method*

Produces an optional widget for conditional statements in multi-statement closures that’s only visible when the condition evaluates to true.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
@export(implementation) static func buildIf<C>(_ content: C?) -> C? where C : Commands
```

## See Also

### Building conditionally

- [`buildEither(first:)`](buildeither(first_)~ccb979.md) — Produces content for a conditional statement in a multi-statement closure when the condition is true.
- [`buildEither(second:)`](buildeither(second_)~3dd8df.md) — Produces content for a conditional statement in a multi-statement closure when the condition is false.
- [`buildLimitedAvailability(_:)`](buildlimitedavailability(__)~d61a01.md) — Processes commands for a conditional compiler-control statement that performs an availability check.
- [`buildExpression(_:)`](buildexpression(__)~e4634c.md) — Builds an expression within the builder.
