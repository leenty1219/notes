---
title: "init(cgAffineTransform:)"
path: /documentation/coreimage/civector/init(cgaffinetransform:)-6o8gl
url: https://developer.apple.com/documentation/coreimage/civector/init(cgaffinetransform:)-6o8gl
kind: init
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS"
---

# init(cgAffineTransform:)

*Initializer*

Initialize a Core Image vector object with six values provided by a `CGAffineTransform` structure.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS

```swift
convenience init(cgAffineTransform t: CGAffineTransform)
```

## Parameters

- `t`: The `CGAffineTransform` structure.

## Return Value

 An initialized [`CIVector`](../civector.md) object of length 6.

## Discussion

The `CGAffineTransform` structure’s `a`, `b`, `c`, `c`, `tx` and `ty` values are stored in the vector’s six values.

## See Also

### Initializing a Vector

- [`init(values:count:)`](init(values_count_)~1a7688.md) — Initialize a Core Image vector object with the specified the values.
- [`init(x:)`](init(x_)~b98d66.md) — Initialize a Core Image vector object with one value.
- [`init(x:y:)`](init(x_y_)-4grr~0e8ff4.md) — Initialize a Core Image vector object with two values.
- [`init(x:y:z:)`](init(x_y_z_)-zais~da3e2a.md) — Initialize a Core Image vector object with three values.
- [`init(x:y:z:w:)`](init(x_y_z_w_)-75emo~477d48.md) — Initialize a Core Image vector object with four values.
- [`init(string:)`](init(string_)~61b880.md) — Initialize a Core Image vector object with values provided in a string representation.
- [`init(cgPoint:)`](init(cgpoint_)-8cf9j~5ebf10.md) — Initialize a Core Image vector object with two values provided by a `CGPoint` structure.
- [`init(cgRect:)`](init(cgrect_)-6bolw~baa95b.md) — Initialize a Core Image vector object with four values provided by a `CGRect` structure.
