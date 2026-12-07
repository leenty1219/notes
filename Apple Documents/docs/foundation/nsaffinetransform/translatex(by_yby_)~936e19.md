---
title: "translateX(by:yBy:)"
path: /documentation/foundation/nsaffinetransform/translatex(by:yby:)
url: https://developer.apple.com/documentation/foundation/nsaffinetransform/translatex(by:yby:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# translateX(by:yBy:)

*Instance Method*

Applies the specified translation factors to the receiver’s transformation matrix.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func translateX(by deltaX: Double, yBy deltaY: Double)
```

## Parameters

- `deltaX`: The number of units to move along the x axis.
- `deltaY`: The number of units to move along the y axis.

## Discussion

Subsequent transformations cause coordinates to be shifted by `deltaX` units along the x axis and by `deltaY` units along the y axis. Translation factors do not affect `NSSize` values, which specify a differential between points.

## See Also

### Accumulating Transformations

- [`rotate(byDegrees:)`](rotate(bydegrees_)~66dd03.md) — Applies a rotation factor (measured in degrees) to the receiver’s transformation matrix.
- [`rotate(byRadians:)`](rotate(byradians_)~64a0c1.md) — Applies a rotation factor (measured in radians) to the receiver’s transformation matrix.
- [`scale(by:)`](scale(by_)~fc3b25.md) — Applies the specified scaling factor along both x and y axes to the receiver’s transformation matrix.
- [`scaleX(by:yBy:)`](scalex(by_yby_)~ee3b7c.md) — Applies scaling factors to each axis of the receiver’s transformation matrix.
- [`append(_:)`](append(__)~1fd0af.md) — Appends the specified matrix to the receiver’s matrix.
- [`prepend(_:)`](prepend(__)~8a1964.md) — Prepends the specified matrix to the receiver’s matrix.
- [`invert()`](invert().md) — Replaces the receiver’s matrix with its inverse matrix.
