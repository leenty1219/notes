---
title: "invalidatePath"
path: /documentation/mapkit/mkoverlaypathview/invalidatepath
url: https://developer.apple.com/documentation/mapkit/mkoverlaypathview/invalidatepath
kind: method
module: MapKit
platforms: "iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# invalidatePath

*Instance Method*

Releases the path associated with the receiver.

**Availability:** iOS 4.0+ (deprecated 7.0), iPadOS 4.0+ (deprecated 7.0), Mac Catalyst 13.1+ (deprecated 13.1)

```occ
- (void) invalidatePath;
```

## Discussion

You can call this method at any time where a change in the path information would require you to recreate the path. This method sets the [`path`](path.md) property to `nil`, which causes the cached path to be released.

## See Also

### Creating and managing the path

- [`path`](path.md) — The current path to use when drawing the overlay. *(deprecated)*
- [`createPath`](createpath.md) — Creates the path for the overlay. *(deprecated)*
