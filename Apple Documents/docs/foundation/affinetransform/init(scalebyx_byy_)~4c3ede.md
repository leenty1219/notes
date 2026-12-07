---
title: "init(scaleByX:byY:)"
path: /documentation/foundation/affinetransform/init(scalebyx:byy:)
url: https://developer.apple.com/documentation/foundation/affinetransform/init(scalebyx:byy:)
kind: init
module: Foundation
platforms: "macOS 10.10+"
---

# init(scaleByX:byY:)

*Initializer*

Creates an affine transformation matrix from scaling values.

**Availability:** macOS 10.10+

```swift
init(scaleByX x: CGFloat, byY y: CGFloat)
```

## Parameters

- `x`: The horizontal scale factor.
- `y`: The vertical scale factor.

## Discussion

The matrix takes the following form:

```swift
[ x  0  0 ]
[ 0  y  0 ]
[ 0  0  1 ]
```

## See Also

### Creating Transforms

- [`init()`](init().md) — Creates an affine transformation matrix with identity values.
- [`init(rotationByDegrees:)`](init(rotationbydegrees_)~3b5a61.md) — Creates an affine transformation matrix from a rotation angle.
- [`init(rotationByRadians:)`](init(rotationbyradians_)~144ef8.md) — Creates an affine transformation matrix from a rotation angle.
- [`init(scale:)`](init(scale_)~3a9814.md) — Creates an affine transformation matrix from scaling a single value.
- [`init(translationByX:byY:)`](init(translationbyx_byy_)~ef596e.md) — Creates an affine transformation matrix from translation values.
- [`init(m11:m12:m21:m22:tX:tY:)`](init(m11_m12_m21_m22_tx_ty_)~42d765.md) — Creates an affine transformation.
