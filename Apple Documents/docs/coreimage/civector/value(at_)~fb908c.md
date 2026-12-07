---
title: "value(at:)"
path: /documentation/coreimage/civector/value(at:)
url: https://developer.apple.com/documentation/coreimage/civector/value(at:)
kind: method
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# value(at:)

*Instance Method*

Returns a value from a specific position in the vector.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
func value(at index: Int) -> CGFloat
```

## Parameters

- `index`: The position in the vector of the value that you want to retrieve.

## Return Value

 The value retrieved from the vector or `0` if the position is undefined.

## Discussion

The numbering of elements in a vector begins with zero.

## See Also

### Getting Values From a Vector

- [`count`](count.md) — The number of items in the vector.
- [`x`](x.md) — The value located in the first position in the vector.
- [`y`](y.md) — The value located in the second position in the vector.
- [`z`](z.md) — The value located in the third position in the vector.
- [`w`](w.md) — The value located in the forth position in the vector.
- [`stringRepresentation`](stringrepresentation.md) — Returns a formatted string with all the values of a `CIVector`.
- [`cgAffineTransformValue`](cgaffinetransformvalue.md) — Returns the values in the vector as a `CGAffineTransformValue` structure.
- [`cgPointValue`](cgpointvalue.md) — Returns the values in the vector as a `CGPoint` structure.
- [`cgRectValue`](cgrectvalue.md) — Returns the values in the vector as a `CGRect` structure.
