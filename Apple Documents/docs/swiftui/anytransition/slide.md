---
title: "slide"
path: /documentation/swiftui/anytransition/slide
url: https://developer.apple.com/documentation/swiftui/anytransition/slide
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# slide

*Type Property*

A transition that inserts by moving in from the leading edge, and removes by moving out towards the trailing edge.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
static var slide: AnyTransition { get }
```

## Discussion

> **See Also**
>
> `AnyTransition.move(edge:)`

## See Also

### Getting built-in transitions

- [`identity`](identity.md) — A transition that returns the input view, unmodified, as the output view.
- [`move(edge:)`](move(edge_)~66373a.md) — Returns a transition that moves the view away, towards the specified edge of the view.
- [`offset(_:)`](offset(__)~3daa2b.md)
- [`offset(x:y:)`](offset(x_y_)~ac9c78.md)
- [`opacity`](opacity.md) — A transition from transparent to opaque on insertion, and from opaque to transparent on removal.
- [`push(from:)`](push(from_)~97c8d7.md) — Creates a transition that when added to a view will animate the view’s insertion by moving it in from the specified edge while fading it in, and animate its removal by moving it out towards the opposite edge and fading it out.
- [`scale`](scale.md) — Returns a transition that scales the view.
- [`scale(scale:anchor:)`](scale(scale_anchor_)~4dfb6f.md) — Returns a transition that scales the view by the specified amount.
