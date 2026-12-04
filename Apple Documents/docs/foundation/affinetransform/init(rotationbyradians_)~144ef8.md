---
title: "init(rotationByRadians:)"
path: /documentation/foundation/affinetransform/init(rotationbyradians:)
url: https://developer.apple.com/documentation/foundation/affinetransform/init(rotationbyradians:)
kind: init
module: Foundation
platforms: "macOS 10.10+"
---

# init(rotationByRadians:)

*Initializer*

Creates an affine transformation matrix from a rotation angle.

**Availability:** macOS 10.10+

```swift
init(rotationByRadians angle: CGFloat)
```

## Parameters

- `angle`: The rotation angle in radians.

## Discussion

The matrix takes the following form:

```swift
[  cos α   sin α  0 ]
[ -sin α   cos α  0 ]
[    0       0    1 ]
```

## See Also

### Creating Transforms

- [`init()`](init().md) — Creates an affine transformation matrix with identity values.
- [`init(rotationByDegrees:)`](init(rotationbydegrees_)~3b5a61.md) — Creates an affine transformation matrix from a rotation angle.
- [`init(scale:)`](init(scale_)~3a9814.md) — Creates an affine transformation matrix from scaling a single value.
- [`init(scaleByX:byY:)`](init(scalebyx_byy_)~4c3ede.md) — Creates an affine transformation matrix from scaling values.
- [`init(translationByX:byY:)`](init(translationbyx_byy_)~ef596e.md) — Creates an affine transformation matrix from translation values.
- [`init(m11:m12:m21:m22:tX:tY:)`](init(m11_m12_m21_m22_tx_ty_)~42d765.md) — Creates an affine transformation.
