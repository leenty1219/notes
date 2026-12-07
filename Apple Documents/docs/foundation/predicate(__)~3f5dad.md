---
title: "Predicate(_:)"
path: /documentation/foundation/predicate(_:)
url: https://developer.apple.com/documentation/foundation/predicate(_:)
kind: macro
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# Predicate(_:)

*Macro*

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
@freestanding(expression) macro Predicate<each Input>(_ body: (repeat each Input) -> Bool) -> Predicate<repeat each Input>
```

## See Also

### Macros

- [`Expression(_:)`](expression(__)~573ba6.md)
