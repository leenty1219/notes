---
title: "offset(x:y:)"
path: /documentation/swiftui/anytransition/offset(x:y:)
url: https://developer.apple.com/documentation/swiftui/anytransition/offset(x:y:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# offset(x:y:)

*Type Method*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static func offset(x: CGFloat = 0, y: CGFloat = 0) -> AnyTransition
```

## See Also

### Getting built-in transitions

- [`identity`](identity.md) — A transition that returns the input view, unmodified, as the output view.
- [`move(edge:)`](move(edge_)~66373a.md) — Returns a transition that moves the view away, towards the specified edge of the view.
- [`offset(_:)`](offset(__)~3daa2b.md)
- [`opacity`](opacity.md) — A transition from transparent to opaque on insertion, and from opaque to transparent on removal.
- [`push(from:)`](push(from_)~97c8d7.md) — Creates a transition that when added to a view will animate the view’s insertion by moving it in from the specified edge while fading it in, and animate its removal by moving it out towards the opposite edge and fading it out.
- [`scale`](scale.md) — Returns a transition that scales the view.
- [`scale(scale:anchor:)`](scale(scale_anchor_)~4dfb6f.md) — Returns a transition that scales the view by the specified amount.
- [`slide`](slide.md) — A transition that inserts by moving in from the leading edge, and removes by moving out towards the trailing edge.
