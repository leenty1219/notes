---
title: "rotate(byDegrees:)"
path: /documentation/foundation/nsaffinetransform/rotate(bydegrees:)
url: https://developer.apple.com/documentation/foundation/nsaffinetransform/rotate(bydegrees:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# rotate(byDegrees:)

*Instance Method*

Applies a rotation factor (measured in degrees) to the receiver’s transformation matrix.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func rotate(byDegrees angle: Double)
```

## Parameters

- `angle`: The rotation angle, measured in degrees.

## Discussion

After invoking this method, applying the receiver’s matrix turns the axes counterclockwise about the current origin by `angle` degrees, in addition to performing all previous transformations.

## See Also

### Accumulating Transformations

- [`rotate(byRadians:)`](rotate(byradians_)~64a0c1.md) — Applies a rotation factor (measured in radians) to the receiver’s transformation matrix.
- [`scale(by:)`](scale(by_)~fc3b25.md) — Applies the specified scaling factor along both x and y axes to the receiver’s transformation matrix.
- [`scaleX(by:yBy:)`](scalex(by_yby_)~ee3b7c.md) — Applies scaling factors to each axis of the receiver’s transformation matrix.
- [`translateX(by:yBy:)`](translatex(by_yby_)~936e19.md) — Applies the specified translation factors to the receiver’s transformation matrix.
- [`append(_:)`](append(__)~1fd0af.md) — Appends the specified matrix to the receiver’s matrix.
- [`prepend(_:)`](prepend(__)~8a1964.md) — Prepends the specified matrix to the receiver’s matrix.
- [`invert()`](invert().md) — Replaces the receiver’s matrix with its inverse matrix.
