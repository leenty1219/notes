---
title: "asymmetric(insertion:removal:)"
path: /documentation/swiftui/anytransition/asymmetric(insertion:removal:)
url: https://developer.apple.com/documentation/swiftui/anytransition/asymmetric(insertion:removal:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# asymmetric(insertion:removal:)

*Type Method*

Provides a composite transition that uses a different transition for insertion versus removal.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static func asymmetric(insertion: AnyTransition, removal: AnyTransition) -> AnyTransition
```

## See Also

### Combining and configuring transitions

- [`animation(_:)`](animation(__)~c3b545.md) — Attaches an animation to this transition.
- [`combined(with:)`](combined(with_)~ecea76.md) — Combines this transition with another, returning a new transition that is the result of both transitions being applied.
