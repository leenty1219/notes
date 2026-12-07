---
title: "containerFrame"
path: /documentation/foundation/nsitemprovider/containerframe
url: https://developer.apple.com/documentation/foundation/nsitemprovider/containerframe
kind: property
module: Foundation
platforms: "macOS 10.10+"
---

# containerFrame

*Instance Property*

The rectangle of the item’s visible content.

**Availability:** macOS 10.10+

```swift
var containerFrame: NSRect { get }
```

## Discussion

The rectangle in this property corresponds to the onscreen frame rectangle of the item. This rectangle may or may not intersect the [`sourceFrame`](sourceframe.md) rectangle of the item. An intersection of the rectangles means that at least part of the item is visible onscreen.

The rectangle in this property may be a clipped version of the source frame or it might be [`NSZeroRect`](../nszerorect.md) if the item is offscreen or the system can’t determine the clipping rectangle. The system treats a value of [`NSZeroRect`](../nszerorect.md) as meaning the item is fully visible.

## See Also

### Getting the provider’s frame

- [`sourceFrame`](sourceframe.md) — The rectangle that the item occupies in the host app’s source window.
