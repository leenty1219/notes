---
title: "combined(with:)"
path: /documentation/swiftui/anytransition/combined(with:)
url: https://developer.apple.com/documentation/swiftui/anytransition/combined(with:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# combined(with:)

*Instance Method*

Combines this transition with another, returning a new transition that is the result of both transitions being applied.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func combined(with other: AnyTransition) -> AnyTransition
```

## See Also

### Combining and configuring transitions

- [`animation(_:)`](animation(__)~c3b545.md) — Attaches an animation to this transition.
- [`asymmetric(insertion:removal:)`](asymmetric(insertion_removal_)~b14387.md) — Provides a composite transition that uses a different transition for insertion versus removal.
