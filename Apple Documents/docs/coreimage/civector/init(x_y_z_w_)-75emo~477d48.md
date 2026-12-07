---
title: "init(x:y:z:w:)"
path: /documentation/coreimage/civector/init(x:y:z:w:)-75emo
url: https://developer.apple.com/documentation/coreimage/civector/init(x:y:z:w:)-75emo
kind: init
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# init(x:y:z:w:)

*Initializer*

Initialize a Core Image vector object with four values.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
convenience init(x: CGFloat, y: CGFloat, z: CGFloat, w: CGFloat)
```

## Parameters

- `x`: The value for the first position in the vector.
- `y`: The value for the second position in the vector.
- `z`: The value for the third position in the vector.
- `w`: The value for the forth position in the vector.

## Return Value

 An initialized [`CIVector`](../civector.md) object of length 4.

## See Also

### Initializing a Vector

- [`init(values:count:)`](init(values_count_)~1a7688.md) — Initialize a Core Image vector object with the specified the values.
- [`init(x:)`](init(x_)~b98d66.md) — Initialize a Core Image vector object with one value.
- [`init(x:y:)`](init(x_y_)-4grr~0e8ff4.md) — Initialize a Core Image vector object with two values.
- [`init(x:y:z:)`](init(x_y_z_)-zais~da3e2a.md) — Initialize a Core Image vector object with three values.
- [`init(string:)`](init(string_)~61b880.md) — Initialize a Core Image vector object with values provided in a string representation.
- [`init(cgAffineTransform:)`](init(cgaffinetransform_)-6o8gl~30b954.md) — Initialize a Core Image vector object with six values provided by a `CGAffineTransform` structure.
- [`init(cgPoint:)`](init(cgpoint_)-8cf9j~5ebf10.md) — Initialize a Core Image vector object with two values provided by a `CGPoint` structure.
- [`init(cgRect:)`](init(cgrect_)-6bolw~baa95b.md) — Initialize a Core Image vector object with four values provided by a `CGRect` structure.
