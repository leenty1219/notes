---
title: "transform(_:)"
path: /documentation/foundation/nsaffinetransform/transform(_:)-6z1xo
url: https://developer.apple.com/documentation/foundation/nsaffinetransform/transform(_:)-6z1xo
kind: method
module: Foundation
platforms: "macOS 10.0+"
---

# transform(_:)

*Instance Method*

Creates and returns a new Bézier path object with each point in the given path transformed by the receiver.

**Availability:** macOS 10.0+

```swift
func transform(_ path: NSBezierPath) -> NSBezierPath
```

## Parameters

- `path`: An object representing the bezier path to be used in the transformation.

## Discussion

The original `NSBezierPath` object is not modified.

## See Also

### Transforming Data and Objects

- [`transform(_:)`](transform(__)-41p16~182022.md) — Applies the receiver’s transform to the specified point and returns the result.
- [`transform(_:)`](transform(__)-5r6ol~62e77e.md) — Applies the receiver’s transform to the specified size and returns the results.
