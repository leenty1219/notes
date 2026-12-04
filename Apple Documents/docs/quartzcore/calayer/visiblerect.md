---
title: "visibleRect"
path: /documentation/quartzcore/calayer/visiblerect
url: https://developer.apple.com/documentation/quartzcore/calayer/visiblerect
kind: property
module: Core Animation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# visibleRect

*Instance Property*

The visible region of the layer in its own coordinate space.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
var visibleRect: CGRect { get }
```

## Discussion

The visible region is the area not clipped by the containing scroll layer.

## See Also

### Scrolling

- [`scroll(_:)`](scroll(__)~5e67fa.md) — Initiates a scroll in the layer’s closest ancestor scroll layer so that the specified point lies at the origin of the scroll layer.
- [`scrollRectToVisible(_:)`](scrollrecttovisible(__)~02a8b3.md) — Initiates a scroll in the layer’s closest ancestor scroll layer so that the specified rectangle becomes visible.
