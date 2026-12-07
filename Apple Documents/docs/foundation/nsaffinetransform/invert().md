---
title: "invert()"
path: /documentation/foundation/nsaffinetransform/invert()
url: https://developer.apple.com/documentation/foundation/nsaffinetransform/invert()
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# invert()

*Instance Method*

Replaces the receiver’s matrix with its inverse matrix.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func invert()
```

## Discussion

Inverse matrices are useful for undoing the effects of a matrix. If a previous point (x,y) was transformed to (x’,y’), inverting the matrix and applying it to point (x’,y’) yields the point (x,y).

You can also use inverse matrices in conjunction with the [`concat()`](concat().md) method to remove the effects of concatenating the matrix to the current transformation matrix of the current graphic context.

## See Also

### Accumulating Transformations

- [`rotate(byDegrees:)`](rotate(bydegrees_)~66dd03.md) — Applies a rotation factor (measured in degrees) to the receiver’s transformation matrix.
- [`rotate(byRadians:)`](rotate(byradians_)~64a0c1.md) — Applies a rotation factor (measured in radians) to the receiver’s transformation matrix.
- [`scale(by:)`](scale(by_)~fc3b25.md) — Applies the specified scaling factor along both x and y axes to the receiver’s transformation matrix.
- [`scaleX(by:yBy:)`](scalex(by_yby_)~ee3b7c.md) — Applies scaling factors to each axis of the receiver’s transformation matrix.
- [`translateX(by:yBy:)`](translatex(by_yby_)~936e19.md) — Applies the specified translation factors to the receiver’s transformation matrix.
- [`append(_:)`](append(__)~1fd0af.md) — Appends the specified matrix to the receiver’s matrix.
- [`prepend(_:)`](prepend(__)~8a1964.md) — Prepends the specified matrix to the receiver’s matrix.
