---
title: "boundingBoxOfPath"
path: /documentation/coregraphics/cgpath/boundingboxofpath
url: https://developer.apple.com/documentation/coregraphics/cgpath/boundingboxofpath
kind: property
module: Core Graphics
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# boundingBoxOfPath

*Instance Property*

Returns the bounding box of a graphics path.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var boundingBoxOfPath: CGRect { get }
```

## Discussion

The path bounding box is the smallest rectangle completely enclosing all points in the path but not including control points for Bézier and quadratic curves. If the path is empty, this value is [`CGRectNull`](../cgrectnull.md).

## See Also

### Examining a Graphics Path

- [`boundingBox`](boundingbox.md) — Returns the bounding box containing all points in a graphics path.
- [`currentPoint`](currentpoint.md) — Returns the current point in a graphics path.
- [`contains(_:using:transform:)`](contains(__using_transform_)~04f7de.md) — Returns whether the specified point is interior to the path.
- [`isEmpty`](isempty.md) — Indicates whether or not a graphics path is empty.
- [`isRect(_:)`](isrect(__)~38d7a5.md) — Indicates whether or not a graphics path represents a rectangle.
