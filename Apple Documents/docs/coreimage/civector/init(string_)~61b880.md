---
title: "init(string:)"
path: /documentation/coreimage/civector/init(string:)
url: https://developer.apple.com/documentation/coreimage/civector/init(string:)
kind: init
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# init(string:)

*Initializer*

Initialize a Core Image vector object with values provided in a string representation.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
convenience init(string representation: String)
```

## Parameters

- `representation`: A string that is in one of the formats returned by the `stringRepresentation` method.

## Return Value

 An initialized [`CIVector`](../civector.md) object.

## See Also

### Initializing a Vector

- [`init(values:count:)`](init(values_count_)~1a7688.md) — Initialize a Core Image vector object with the specified the values.
- [`init(x:)`](init(x_)~b98d66.md) — Initialize a Core Image vector object with one value.
- [`init(x:y:)`](init(x_y_)-4grr~0e8ff4.md) — Initialize a Core Image vector object with two values.
- [`init(x:y:z:)`](init(x_y_z_)-zais~da3e2a.md) — Initialize a Core Image vector object with three values.
- [`init(x:y:z:w:)`](init(x_y_z_w_)-75emo~477d48.md) — Initialize a Core Image vector object with four values.
- [`init(cgAffineTransform:)`](init(cgaffinetransform_)-6o8gl~30b954.md) — Initialize a Core Image vector object with six values provided by a `CGAffineTransform` structure.
- [`init(cgPoint:)`](init(cgpoint_)-8cf9j~5ebf10.md) — Initialize a Core Image vector object with two values provided by a `CGPoint` structure.
- [`init(cgRect:)`](init(cgrect_)-6bolw~baa95b.md) — Initialize a Core Image vector object with four values provided by a `CGRect` structure.
