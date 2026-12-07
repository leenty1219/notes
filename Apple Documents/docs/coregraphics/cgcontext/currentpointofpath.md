---
title: "currentPointOfPath"
path: /documentation/coregraphics/cgcontext/currentpointofpath
url: https://developer.apple.com/documentation/coregraphics/cgcontext/currentpointofpath
kind: property
module: Core Graphics
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# currentPointOfPath

*Instance Property*

Returns the current point in a non-empty path.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var currentPointOfPath: CGPoint { get }
```

## See Also

### Examining the Current Graphics Path

- [`boundingBoxOfPath`](boundingboxofpath.md) — Returns the smallest rectangle that contains the current path.
- [`isPathEmpty`](ispathempty.md) — Indicates whether the current path contains any subpaths.
- [`pathContains(_:mode:)`](pathcontains(__mode_)~c8ef86.md) — Checks to see whether the specified point is contained in the current path.
