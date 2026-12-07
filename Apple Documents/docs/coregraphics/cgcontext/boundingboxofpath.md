---
title: "boundingBoxOfPath"
path: /documentation/coregraphics/cgcontext/boundingboxofpath
url: https://developer.apple.com/documentation/coregraphics/cgcontext/boundingboxofpath
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# boundingBoxOfPath

*Instance Property*

Returns the smallest rectangle that contains the current path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var boundingBoxOfPath: CGRect { get }
```

## Discussion

The bounding box is the smallest rectangle completely enclosing all points in a path, including control points for Bézier cubic and quadratic curves.

## See Also

### Examining the Current Graphics Path

- [`currentPointOfPath`](currentpointofpath.md) — Returns the current point in a non-empty path.
- [`isPathEmpty`](ispathempty.md) — Indicates whether the current path contains any subpaths.
- [`pathContains(_:mode:)`](pathcontains(__mode_)~c8ef86.md) — Checks to see whether the specified point is contained in the current path.
