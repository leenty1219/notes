---
title: "intersect(with:)"
path: /documentation/coreimage/cifiltershape/intersect(with:)-2o2n8
url: https://developer.apple.com/documentation/coreimage/cifiltershape/intersect(with:)-2o2n8
kind: method
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# intersect(with:)

*Instance Method*

Creates a filter shape that represents the intersection of the current filter shape and a rectangle.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
func intersect(with r: CGRect) -> CIFilterShape
```

## Parameters

- `r`: A rectangle. Core Image uses the rectangle specified by integer parts of the width and height.

## Return Value

The filter shape that results from the intersection

## See Also

### Modifying a Filter Shape

- [`insetBy(x:y:)`](insetby(x_y_)~b4c9db.md) — Modifies a filter shape object so that it is inset by the specified x and y values.
- [`intersect(with:)`](intersect(with_)-8iw~21b694.md) — Creates a filter shape object that represents the intersection of the current filter shape and the specified filter shape object.
- [`transform(by:interior:)`](transform(by_interior_)~0c6a3b.md) — Creates a filter shape that results from applying a transform to the current filter shape.
- [`union(with:)`](union(with_)-52mnd~ff4b7b.md) — Creates a filter shape that results from the union of the current filter shape and another filter shape object.
- [`union(with:)`](union(with_)-75ebo~12ce89.md) — Creates a filter shape that results from the union of the current filter shape and a rectangle.
