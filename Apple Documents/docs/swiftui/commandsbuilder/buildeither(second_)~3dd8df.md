---
title: "buildEither(second:)"
path: /documentation/swiftui/commandsbuilder/buildeither(second:)
url: https://developer.apple.com/documentation/swiftui/commandsbuilder/buildeither(second:)
kind: method
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# buildEither(second:)

*Type Method*

Produces content for a conditional statement in a multi-statement closure when the condition is false.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
@export(implementation) static func buildEither<T, F>(second: F) -> _ConditionalContent<T, F> where T : Commands, F : Commands
```

## See Also

### Building conditionally

- [`buildEither(first:)`](buildeither(first_)~ccb979.md) — Produces content for a conditional statement in a multi-statement closure when the condition is true.
- [`buildIf(_:)`](buildif(__)~8a6c2e.md) — Produces an optional widget for conditional statements in multi-statement closures that’s only visible when the condition evaluates to true.
- [`buildLimitedAvailability(_:)`](buildlimitedavailability(__)~d61a01.md) — Processes commands for a conditional compiler-control statement that performs an availability check.
- [`buildExpression(_:)`](buildexpression(__)~e4634c.md) — Builds an expression within the builder.
