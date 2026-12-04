---
title: "automatic"
path: /documentation/swiftui/customhovereffect/automatic
url: https://developer.apple.com/documentation/swiftui/customhovereffect/automatic
kind: property
module: SwiftUI
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, tvOS 18.0+, visionOS 2.0+"
---

# automatic

*Type Property*

The default hover effect based on the surrounding context.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, tvOS 18.0+, visionOS 2.0+

```swift
nonisolated static var automatic: AutomaticHoverEffect { get }
```

## Discussion

The automatic effect will resolve to any [`defaultHoverEffect(_:)`](../view/defaulthovereffect(__)~b99167.md) applied to the current View hierarchy, or a system-defined effect if no default effect has been defined.

## See Also

### Getting built-in hover effects

- [`empty`](empty.md) — An effect that applies no changes when hovered.
- [`highlight`](highlight.md) — A hover effect that highlights views using a light source to indicate position.
- [`lift`](lift.md) — A hover effect that slides the pointer under the view and disappears as the view scales up and gains a shadow.
