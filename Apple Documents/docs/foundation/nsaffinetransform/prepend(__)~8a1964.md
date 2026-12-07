---
title: "prepend(_:)"
path: /documentation/foundation/nsaffinetransform/prepend(_:)
url: https://developer.apple.com/documentation/foundation/nsaffinetransform/prepend(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# prepend(_:)

*Instance Method*

Prepends the specified matrix to the receiver’s matrix.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func prepend(_ transform: NSAffineTransform)
```
*Platforms: Mac Catalyst*

```swift
func prepend(_ transform: AffineTransform)
```
*Platforms: macOS*

## Parameters

- `transform`: The matrix to prepend to the receiver.

## Discussion

This method multiplies the matrix in `transform` by the receiver’s matrix and replaces the receiver’s matrix with the result. This type of operation is the same as applying the transformations in `transform` followed by the transformations in the receiver.

## See Also

### Accumulating Transformations

- [`rotate(byDegrees:)`](rotate(bydegrees_)~66dd03.md) — Applies a rotation factor (measured in degrees) to the receiver’s transformation matrix.
- [`rotate(byRadians:)`](rotate(byradians_)~64a0c1.md) — Applies a rotation factor (measured in radians) to the receiver’s transformation matrix.
- [`scale(by:)`](scale(by_)~fc3b25.md) — Applies the specified scaling factor along both x and y axes to the receiver’s transformation matrix.
- [`scaleX(by:yBy:)`](scalex(by_yby_)~ee3b7c.md) — Applies scaling factors to each axis of the receiver’s transformation matrix.
- [`translateX(by:yBy:)`](translatex(by_yby_)~936e19.md) — Applies the specified translation factors to the receiver’s transformation matrix.
- [`append(_:)`](append(__)~1fd0af.md) — Appends the specified matrix to the receiver’s matrix.
- [`invert()`](invert().md) — Replaces the receiver’s matrix with its inverse matrix.
