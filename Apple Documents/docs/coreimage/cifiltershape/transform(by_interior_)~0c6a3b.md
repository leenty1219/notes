---
title: "transform(by:interior:)"
path: /documentation/coreimage/cifiltershape/transform(by:interior:)
url: https://developer.apple.com/documentation/coreimage/cifiltershape/transform(by:interior:)
kind: method
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# transform(by:interior:)

*Instance Method*

Creates a filter shape that results from applying a transform to the current filter shape.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
func transform(by m: CGAffineTransform, interior flag: Bool) -> CIFilterShape
```

## Parameters

- `m`: A transform.
- `flag`: `false` specifies that the new filter shape object can contain all the pixels in the transformed shape (and possibly some that are outside the transformed shape). `true` specifies that the new filter shape object can contain  a subset of the pixels in the transformed shape (but none of those outside the transformed shape).

## Return Value

The transformed filter shape object.

## See Also

### Modifying a Filter Shape

- [`insetBy(x:y:)`](insetby(x_y_)~b4c9db.md) — Modifies a filter shape object so that it is inset by the specified x and y values.
- [`intersect(with:)`](intersect(with_)-8iw~21b694.md) — Creates a filter shape object that represents the intersection of the current filter shape and the specified filter shape object.
- [`intersect(with:)`](intersect(with_)-2o2n8~92e59e.md) — Creates a filter shape that represents the intersection of the current filter shape and a rectangle.
- [`union(with:)`](union(with_)-52mnd~ff4b7b.md) — Creates a filter shape that results from the union of the current filter shape and another filter shape object.
- [`union(with:)`](union(with_)-75ebo~12ce89.md) — Creates a filter shape that results from the union of the current filter shape and a rectangle.
