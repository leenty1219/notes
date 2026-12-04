---
title: "scale(by:)"
path: /documentation/foundation/nsaffinetransform/scale(by:)
url: https://developer.apple.com/documentation/foundation/nsaffinetransform/scale(by:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# scale(by:)

*Instance Method*

Applies the specified scaling factor along both x and y axes to the receiver’s transformation matrix.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func scale(by scale: Double)
```

## Parameters

- `scale`: The scaling factor to apply to both axes. Specifying a negative value has the effect of inverting the direction of the axes in addition to scaling them. A scaling factor of 1.0 scales the content to exactly the same size.

## Discussion

After invoking this method, applying the receiver’s matrix modifies the unit lengths along the current x and y axes by a factor of `scale`, in addition to performing all previous transformations.

## See Also

### Accumulating Transformations

- [`rotate(byDegrees:)`](rotate(bydegrees_)~66dd03.md) — Applies a rotation factor (measured in degrees) to the receiver’s transformation matrix.
- [`rotate(byRadians:)`](rotate(byradians_)~64a0c1.md) — Applies a rotation factor (measured in radians) to the receiver’s transformation matrix.
- [`scaleX(by:yBy:)`](scalex(by_yby_)~ee3b7c.md) — Applies scaling factors to each axis of the receiver’s transformation matrix.
- [`translateX(by:yBy:)`](translatex(by_yby_)~936e19.md) — Applies the specified translation factors to the receiver’s transformation matrix.
- [`append(_:)`](append(__)~1fd0af.md) — Appends the specified matrix to the receiver’s matrix.
- [`prepend(_:)`](prepend(__)~8a1964.md) — Prepends the specified matrix to the receiver’s matrix.
- [`invert()`](invert().md) — Replaces the receiver’s matrix with its inverse matrix.
