---
title: "currentPoint"
path: /documentation/coregraphics/cgpath/currentpoint
url: https://developer.apple.com/documentation/coregraphics/cgpath/currentpoint
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# currentPoint

*Instance Property*

Returns the current point in a graphics path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var currentPoint: CGPoint { get }
```

## Discussion

If the path is empty—that is, if it has no elements—this function returns [`CGPointZero`](../cgpointzero.md) (see [CGGeometry](../cggeometry.md)). To determine whether a path is empty, use [`isEmpty`](isempty.md).

## See Also

### Examining a Graphics Path

- [`boundingBox`](boundingbox.md) — Returns the bounding box containing all points in a graphics path.
- [`boundingBoxOfPath`](boundingboxofpath.md) — Returns the bounding box of a graphics path.
- [`contains(_:using:transform:)`](contains(__using_transform_)~04f7de.md) — Returns whether the specified point is interior to the path.
- [`isEmpty`](isempty.md) — Indicates whether or not a graphics path is empty.
- [`isRect(_:)`](isrect(__)~38d7a5.md) — Indicates whether or not a graphics path represents a rectangle.
