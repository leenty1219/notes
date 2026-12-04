---
title: "scrollRectToVisible(_:)"
path: /documentation/quartzcore/calayer/scrollrecttovisible(_:)
url: https://developer.apple.com/documentation/quartzcore/calayer/scrollrecttovisible(_:)
kind: method
module: Core Animation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# scrollRectToVisible(_:)

*Instance Method*

Initiates a scroll in the layer’s closest ancestor scroll layer so that the specified rectangle becomes visible.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
func scrollRectToVisible(_ r: CGRect)
```

## Parameters

- `r`: The rectangle to be made visible.

## Discussion

If the layer is not contained by a [`CAScrollLayer`](../cascrolllayer.md) object, this method does nothing.

## See Also

### Scrolling

- [`visibleRect`](visiblerect.md) — The visible region of the layer in its own coordinate space.
- [`scroll(_:)`](scroll(__)~5e67fa.md) — Initiates a scroll in the layer’s closest ancestor scroll layer so that the specified point lies at the origin of the scroll layer.
