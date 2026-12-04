---
title: "path"
path: /documentation/mapkit/mkoverlaypathview/path
url: https://developer.apple.com/documentation/mapkit/mkoverlaypathview/path
kind: property
module: MapKit
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# path

*Instance Property*

The current path to use when drawing the overlay.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
@property CGPathRef path;
```

## Discussion

Getting the value of this property causes the path to be created (using the [`createPath`](createpath.md) method) if it does not already exist. You can also assign a path object to this property explicitly.

When assigning a new path object to this property, the receiver retains the path you specify.

## See Also

### Creating and managing the path

- [`createPath`](createpath.md) — Creates the path for the overlay. *(deprecated)*
- [`invalidatePath`](invalidatepath.md) — Releases the path associated with the receiver. *(deprecated)*
