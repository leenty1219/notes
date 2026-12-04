---
title: "cgAffineTransformValue"
path: /documentation/coreimage/civector/cgaffinetransformvalue
url: https://developer.apple.com/documentation/coreimage/civector/cgaffinetransformvalue
kind: property
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS, visionOS 1.0+"
---

# cgAffineTransformValue

*Instance Property*

Returns the values in the vector as a `CGAffineTransformValue` structure.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS, visionOS 1.0+

```swift
var cgAffineTransformValue: CGAffineTransform { get }
```

## Return Value

 Reading this property creates a `CGAffineTransformValue` structure from the first six values in the vector.

## See Also

### Getting Values From a Vector

- [`value(at:)`](value(at_)~fb908c.md) — Returns a value from a specific position in the vector.
- [`count`](count.md) — The number of items in the vector.
- [`x`](x.md) — The value located in the first position in the vector.
- [`y`](y.md) — The value located in the second position in the vector.
- [`z`](z.md) — The value located in the third position in the vector.
- [`w`](w.md) — The value located in the forth position in the vector.
- [`stringRepresentation`](stringrepresentation.md) — Returns a formatted string with all the values of a `CIVector`.
- [`cgPointValue`](cgpointvalue.md) — Returns the values in the vector as a `CGPoint` structure.
- [`cgRectValue`](cgrectvalue.md) — Returns the values in the vector as a `CGRect` structure.
