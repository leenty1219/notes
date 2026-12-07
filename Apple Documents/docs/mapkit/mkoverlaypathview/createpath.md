---
title: "createPath"
path: /documentation/mapkit/mkoverlaypathview/createpath
url: https://developer.apple.com/documentation/mapkit/mkoverlaypathview/createpath
kind: method
module: MapKit
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# createPath

*Instance Method*

Creates the path for the overlay.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
- (void) createPath;
```

## Discussion

The default implementation of this method does nothing. Subclasses should override it and use it to create the [`CGPath`](../../coregraphics/cgpath.md) data type to be used for drawing. After creating the path, your implementation should then assign it to the [`path`](path.md) property.

## See Also

### Creating and managing the path

- [`path`](path.md) — The current path to use when drawing the overlay. *(deprecated)*
- [`invalidatePath`](invalidatepath.md) — Releases the path associated with the receiver. *(deprecated)*
