---
title: "insetBy(x:y:)"
path: /documentation/coreimage/cifiltershape/insetby(x:y:)
url: https://developer.apple.com/documentation/coreimage/cifiltershape/insetby(x:y:)
kind: method
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# insetBy(x:y:)

*Instance Method*

Modifies a filter shape object so that it is inset by the specified x and y values.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
func insetBy(x dx: Int32, y dy: Int32) -> CIFilterShape
```

## Parameters

- `dx`: A value that specifies an inset in the x direction.
- `dy`: A value that specifies an inset in the y direction.

## See Also

### Modifying a Filter Shape

- [`intersect(with:)`](intersect(with_)-8iw~21b694.md) — Creates a filter shape object that represents the intersection of the current filter shape and the specified filter shape object.
- [`intersect(with:)`](intersect(with_)-2o2n8~92e59e.md) — Creates a filter shape that represents the intersection of the current filter shape and a rectangle.
- [`transform(by:interior:)`](transform(by_interior_)~0c6a3b.md) — Creates a filter shape that results from applying a transform to the current filter shape.
- [`union(with:)`](union(with_)-52mnd~ff4b7b.md) — Creates a filter shape that results from the union of the current filter shape and another filter shape object.
- [`union(with:)`](union(with_)-75ebo~12ce89.md) — Creates a filter shape that results from the union of the current filter shape and a rectangle.
