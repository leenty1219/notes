---
title: "append(_:)"
path: /documentation/foundation/nsaffinetransform/append(_:)
url: https://developer.apple.com/documentation/foundation/nsaffinetransform/append(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# append(_:)

*Instance Method*

Appends the specified matrix to the receiver’s matrix.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func append(_ transform: NSAffineTransform)
```
*Platforms: Mac Catalyst*

```swift
func append(_ transform: AffineTransform)
```
*Platforms: macOS*

## Parameters

- `transform`: The matrix to append to the receiver.

## Discussion

This method multiplies the receiver’s matrix by the matrix in `aTransform` and replaces the receiver’s matrix with the results. This type of operation is the same as applying the transformations in the receiver followed by the transformations in `aTransform`.

## See Also

### Accumulating Transformations

- [`rotate(byDegrees:)`](rotate(bydegrees_)~66dd03.md) — Applies a rotation factor (measured in degrees) to the receiver’s transformation matrix.
- [`rotate(byRadians:)`](rotate(byradians_)~64a0c1.md) — Applies a rotation factor (measured in radians) to the receiver’s transformation matrix.
- [`scale(by:)`](scale(by_)~fc3b25.md) — Applies the specified scaling factor along both x and y axes to the receiver’s transformation matrix.
- [`scaleX(by:yBy:)`](scalex(by_yby_)~ee3b7c.md) — Applies scaling factors to each axis of the receiver’s transformation matrix.
- [`translateX(by:yBy:)`](translatex(by_yby_)~936e19.md) — Applies the specified translation factors to the receiver’s transformation matrix.
- [`prepend(_:)`](prepend(__)~8a1964.md) — Prepends the specified matrix to the receiver’s matrix.
- [`invert()`](invert().md) — Replaces the receiver’s matrix with its inverse matrix.
