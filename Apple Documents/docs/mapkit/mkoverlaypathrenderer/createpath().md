---
title: "createPath()"
path: /documentation/mapkit/mkoverlaypathrenderer/createpath()
url: https://developer.apple.com/documentation/mapkit/mkoverlaypathrenderer/createpath()
kind: method
module: MapKit
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+"
---

# createPath()

*Instance Method*

Creates the path for the overlay.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.2+, visionOS 1.0+

```swift
func createPath()
```

## Discussion

The default implementation of this method does nothing. Subclasses can override it and use it to create the [`CGPath`](../../coregraphics/cgpath.md) data type the subclass uses for drawing. After creating the path, your implementation needs to assign it to the [`path`](path.md) property.

## See Also

### Creating and managing the path

- [`path`](path.md) — The path representing the overlay’s shape.
- [`invalidatePath()`](invalidatepath().md) — Updates the path associated with the overlay renderer.
