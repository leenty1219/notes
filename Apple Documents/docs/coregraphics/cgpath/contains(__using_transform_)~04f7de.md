---
title: "contains(_:using:transform:)"
path: /documentation/coregraphics/cgpath/contains(_:using:transform:)
url: https://developer.apple.com/documentation/coregraphics/cgpath/contains(_:using:transform:)
kind: method
module: Core Graphics
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# contains(_:using:transform:)

*Instance Method*

Returns whether the specified point is interior to the path.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 7.0+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func contains(_ point: CGPoint, using rule: CGPathFillRule = .winding, transform: CGAffineTransform = .identity) -> Bool
```

## Parameters

- `point`: The point to check.
- `rule`: The rule for determining which areas to treat as the interior of the path. Defaults to the [`CGPathFillRule.winding`](../cgpathfillrule/winding.md) rule if not specified.
- `transform`: An affine transform to apply to the point before checking for containment in the path. Defaults to the [`CGAffineTransformIdentity`](../cgaffinetransformidentity.md) transform if not specified.

## Return Value

[`true`](../../swift/true.md) if the point is interior to the path; otherwise, [`false`](../../swift/false.md).

## Discussion

A point is contained in a path if it would be inside the painted region when the path is filled.

## See Also

### Related Documentation

- [`CGPathFillRule`](../cgpathfillrule.md) — Rules for determining which regions are interior to a path, used by the [`fillPath(using:)`](../cgcontext/fillpath(using_)~fdc08a.md) and [`clip(using:)`](../cgcontext/clip(using_)~38d95c.md) methods.

### Examining a Graphics Path

- [`boundingBox`](boundingbox.md) — Returns the bounding box containing all points in a graphics path.
- [`boundingBoxOfPath`](boundingboxofpath.md) — Returns the bounding box of a graphics path.
- [`currentPoint`](currentpoint.md) — Returns the current point in a graphics path.
- [`isEmpty`](isempty.md) — Indicates whether or not a graphics path is empty.
- [`isRect(_:)`](isrect(__)~38d7a5.md) — Indicates whether or not a graphics path represents a rectangle.
