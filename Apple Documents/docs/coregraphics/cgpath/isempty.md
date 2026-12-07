---
title: "isEmpty"
path: /documentation/coregraphics/cgpath/isempty
url: https://developer.apple.com/documentation/coregraphics/cgpath/isempty
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# isEmpty

*Instance Property*

Indicates whether or not a graphics path is empty.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var isEmpty: Bool { get }
```

## Discussion

An empty path contains no elements.

## See Also

### Examining a Graphics Path

- [`boundingBox`](boundingbox.md) — Returns the bounding box containing all points in a graphics path.
- [`boundingBoxOfPath`](boundingboxofpath.md) — Returns the bounding box of a graphics path.
- [`currentPoint`](currentpoint.md) — Returns the current point in a graphics path.
- [`contains(_:using:transform:)`](contains(__using_transform_)~04f7de.md) — Returns whether the specified point is interior to the path.
- [`isRect(_:)`](isrect(__)~38d7a5.md) — Indicates whether or not a graphics path represents a rectangle.
