---
title: "Expression(_:)"
path: /documentation/foundation/expression(_:)
url: https://developer.apple.com/documentation/foundation/expression(_:)
kind: macro
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# Expression(_:)

*Macro*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
@freestanding(expression) macro Expression<each Input, Output>(_ body: (repeat each Input) -> Output) -> Expression<repeat each Input, Output>
```

## See Also

### Macros

- [`Predicate(_:)`](predicate(__)~3f5dad.md)
