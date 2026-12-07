---
title: "push(from:)"
path: /documentation/swiftui/anytransition/push(from:)
url: https://developer.apple.com/documentation/swiftui/anytransition/push(from:)
kind: method
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# push(from:)

*Type Method*

Creates a transition that when added to a view will animate the view’s insertion by moving it in from the specified edge while fading it in, and animate its removal by moving it out towards the opposite edge and fading it out.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static func push(from edge: Edge) -> AnyTransition
```

## Parameters

- `edge`: The edge from which the view will be animated in.

## Return Value

A transition that animates a view by moving and fading it.

## See Also

### Getting built-in transitions

- [`identity`](identity.md) — A transition that returns the input view, unmodified, as the output view.
- [`move(edge:)`](move(edge_)~66373a.md) — Returns a transition that moves the view away, towards the specified edge of the view.
- [`offset(_:)`](offset(__)~3daa2b.md)
- [`offset(x:y:)`](offset(x_y_)~ac9c78.md)
- [`opacity`](opacity.md) — A transition from transparent to opaque on insertion, and from opaque to transparent on removal.
- [`scale`](scale.md) — Returns a transition that scales the view.
- [`scale(scale:anchor:)`](scale(scale_anchor_)~4dfb6f.md) — Returns a transition that scales the view by the specified amount.
- [`slide`](slide.md) — A transition that inserts by moving in from the leading edge, and removes by moving out towards the trailing edge.
