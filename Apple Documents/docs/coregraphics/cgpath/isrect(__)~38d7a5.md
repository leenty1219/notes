---
title: "isRect(_:)"
path: /documentation/coregraphics/cgpath/isrect(_:)
url: https://developer.apple.com/documentation/coregraphics/cgpath/isrect(_:)
kind: method
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# isRect(_:)

*Instance Method*

Indicates whether or not a graphics path represents a rectangle.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
func isRect(_ rect: UnsafeMutablePointer<CGRect>?) -> Bool
```

## Parameters

- `rect`: On input, a pointer to an uninitialized rectangle. If the specified path represents a rectangle, on return contains a copy of the rectangle.

## Return Value

A Boolean value that indicates whether the specified path represents a rectangle. If the path represents a rectangle, returns [`true`](../../swift/true.md).

## See Also

### Examining a Graphics Path

- [`boundingBox`](boundingbox.md) — Returns the bounding box containing all points in a graphics path.
- [`boundingBoxOfPath`](boundingboxofpath.md) — Returns the bounding box of a graphics path.
- [`currentPoint`](currentpoint.md) — Returns the current point in a graphics path.
- [`contains(_:using:transform:)`](contains(__using_transform_)~04f7de.md) — Returns whether the specified point is interior to the path.
- [`isEmpty`](isempty.md) — Indicates whether or not a graphics path is empty.
