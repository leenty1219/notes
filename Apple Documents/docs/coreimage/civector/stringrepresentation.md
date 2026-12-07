---
title: "stringRepresentation"
path: /documentation/coreimage/civector/stringrepresentation
url: https://developer.apple.com/documentation/coreimage/civector/stringrepresentation
kind: property
module: Core Image
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+"
---

# stringRepresentation

*Instance Property*

Returns a formatted string with all the values of a `CIVector`.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS, visionOS 1.0+

```swift
var stringRepresentation: String { get }
```

## Discussion

Some example string representations of vectors:

| `CIVector` | `stringRepresentation` |
|---|---|
| `[CIVector vectorWithX:1.0 Y:0.5 Z:0.3]` | `"[1.0 0.5 0.3]"` |
| `[CIVector vectorWithX:10.0 Y:23.0]` | `"[10.0 23.0]"` |

To create a [`CIVector`](../civector.md) object from a string representation, use the [`vectorWithString:`](vectorwithstring_~e92b9f.md) method.

## See Also

### Getting Values From a Vector

- [`value(at:)`](value(at_)~fb908c.md) — Returns a value from a specific position in the vector.
- [`count`](count.md) — The number of items in the vector.
- [`x`](x.md) — The value located in the first position in the vector.
- [`y`](y.md) — The value located in the second position in the vector.
- [`z`](z.md) — The value located in the third position in the vector.
- [`w`](w.md) — The value located in the forth position in the vector.
- [`cgAffineTransformValue`](cgaffinetransformvalue.md) — Returns the values in the vector as a `CGAffineTransformValue` structure.
- [`cgPointValue`](cgpointvalue.md) — Returns the values in the vector as a `CGPoint` structure.
- [`cgRectValue`](cgrectvalue.md) — Returns the values in the vector as a `CGRect` structure.
