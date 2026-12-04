---
title: "Transforms"
path: /documentation/quartzcore/transforms
url: https://developer.apple.com/documentation/quartzcore/transforms
kind: collectionGroup
module: Core Animation
---

# Transforms

*API Collection*

Define transform matrices to apply affine transformations to layers in Core Animation.

## Topics

### Creating Transforms

- [`CATransform3DMakeTranslation(_:_:_:)`](catransform3dmaketranslation(______)~72e7e8.md) — Returns a transform that translates by `(tx, ty, tz)`.
- [`CATransform3DMakeScale(_:_:_:)`](catransform3dmakescale(______)~4d327d.md) — Returns a transform that scales by `(sx, sy, sz)`.
- [`CATransform3DMakeRotation(_:_:_:_:)`](catransform3dmakerotation(________)~65ff26.md) — Returns a transform that rotates by `angle` radians about the vector `(x, y, z)`.

### Chaining Transforms

- [`CATransform3DConcat(_:_:)`](catransform3dconcat(____)~008154.md) — Concatenates `b` to `a` and returns the result: `t = a * b`.
- [`CATransform3DTranslate(_:_:_:_:)`](catransform3dtranslate(________)~08bc8b.md) — Translates `t` by `(tx, ty, tz)` and returns the result: `t` `= translate(tx, ty, tz) * t`.
- [`CATransform3DScale(_:_:_:_:)`](catransform3dscale(________)~0f6f0a.md) — Scales `t` by `(sx, sy, sz)` and returns the result: `t = scale(sx, sy, sz) * t`.
- [`CATransform3DRotate(_:_:_:_:_:)`](catransform3drotate(__________)~f3bcb0.md) — Rotates `t` by `angle` radians about the vector `(x, y, z)` and returns the result.

### Inverting a Transform

- [`CATransform3DInvert(_:)`](catransform3dinvert(__)~668bd1.md) — Inverts `t` and returns the result.

### Determining Transform Properties

- [`CATransform3DIsAffine(_:)`](catransform3disaffine(__)~bba400.md) — Returns a Boolean value that indicates whether a transform can be exactly represented by an affine transform.
- [`CATransform3DIsIdentity(_:)`](catransform3disidentity(__)~a0bcd0.md) — Returns a Boolean value that indicates whether the transform is the identity transform.
- [`CATransform3DEqualToTransform(_:_:)`](catransform3dequaltotransform(____)~3de450.md) — Returns a Boolean value that indicates whether the two transforms are exactly equal.

### Converting to and from Core Graphics Affine Transforms

- [`CATransform3DMakeAffineTransform(_:)`](catransform3dmakeaffinetransform(__)~b19d48.md) — Returns a transform with the same effect as affine transform `m`.
- [`CATransform3DGetAffineTransform(_:)`](catransform3dgetaffinetransform(__)~eef3ce.md) — Returns the affine transform represented by `t`.

### Data Types

- [`CATransform3D`](catransform3d.md) — The standard transform matrix used throughout Core Animation.

### Constants

- [`CATransform3DIdentity`](catransform3didentity.md) — The identity transform: `[1 0 0 0; 0 1 0 0; 0 0 1 0; 0 0 0 1]`.
