---
title: "scroll(_:)"
path: /documentation/quartzcore/calayer/scroll(_:)
url: https://developer.apple.com/documentation/quartzcore/calayer/scroll(_:)
kind: method
module: Core Animation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# scroll(_:)

*Instance Method*

Initiates a scroll in the layer’s closest ancestor scroll layer so that the specified point lies at the origin of the scroll layer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
func scroll(_ p: CGPoint)
```

## Parameters

- `p`: The point in the current layer that should be scrolled into position.

## Discussion

If the layer is not contained by a [`CAScrollLayer`](../cascrolllayer.md) object, this method does nothing.

## See Also

### Scrolling

- [`visibleRect`](visiblerect.md) — The visible region of the layer in its own coordinate space.
- [`scrollRectToVisible(_:)`](scrollrecttovisible(__)~02a8b3.md) — Initiates a scroll in the layer’s closest ancestor scroll layer so that the specified rectangle becomes visible.
