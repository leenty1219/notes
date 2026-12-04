---
title: "CGPathEqualToPath"
path: /documentation/coregraphics/cgpathequaltopath
url: https://developer.apple.com/documentation/coregraphics/cgpathequaltopath
kind: func
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# CGPathEqualToPath

*Function*

Indicates whether two graphics paths are equivalent.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS, visionOS 1.0+, watchOS 2.0+

```occ
extern bool CGPathEqualToPath(CGPathRef path1, CGPathRef path2);
```

## Parameters

- `path1`: The first path being compared.
- `path2`: The second path being compared.

## Return Value

A Boolean value that indicates whether or not the two specified paths contain the same sequence of path elements. If the paths are not the same, returns [`false`](../swift/false.md).

## See Also

### Examining a Graphics Path

- [`boundingBox`](cgpath/boundingbox.md) — Returns the bounding box containing all points in a graphics path.
- [`boundingBoxOfPath`](cgpath/boundingboxofpath.md) — Returns the bounding box of a graphics path.
- [`currentPoint`](cgpath/currentpoint.md) — Returns the current point in a graphics path.
- [`CGPathContainsPoint`](cgpathcontainspoint.md) — Checks whether a point is contained in a graphics path.
- [`isEmpty`](cgpath/isempty.md) — Indicates whether or not a graphics path is empty.
- [`isRect(_:)`](cgpath/isrect(__)~38d7a5.md) — Indicates whether or not a graphics path represents a rectangle.
