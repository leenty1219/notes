---
title: "sourceFrame"
path: /documentation/foundation/nsitemprovider/sourceframe
url: https://developer.apple.com/documentation/foundation/nsitemprovider/sourceframe
kind: property
module: Foundation
platforms: "macOS 10.10+"
---

# sourceFrame

*Instance Property*

The rectangle that the item occupies in the host app’s source window.

**Availability:** macOS 10.10+

```swift
var sourceFrame: NSRect { get }
```

## Discussion

This property contains the rectangle, in screen coordinates, that encloses the item. This rectangle includes areas that might be clipped and not currently visible onscreen.

## See Also

### Getting the provider’s frame

- [`containerFrame`](containerframe.md) — The rectangle of the item’s visible content.
