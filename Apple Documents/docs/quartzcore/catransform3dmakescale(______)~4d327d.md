---
title: "CATransform3DMakeScale(_:_:_:)"
path: /documentation/quartzcore/catransform3dmakescale(_:_:_:)
url: https://developer.apple.com/documentation/quartzcore/catransform3dmakescale(_:_:_:)
kind: func
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CATransform3DMakeScale(_:_:_:)

*Function*

Returns a transform that scales by `(sx, sy, sz)`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func CATransform3DMakeScale(_ sx: CGFloat, _ sy: CGFloat, _ sz: CGFloat) -> CATransform3D
```

## Discussion

`t = [sx 0 0 0; 0 sy 0 0; 0 0 sz 0; 0 0 0 1].`

## See Also

### Creating Transforms

- [`CATransform3DMakeTranslation(_:_:_:)`](catransform3dmaketranslation(______)~72e7e8.md) — Returns a transform that translates by `(tx, ty, tz)`.
- [`CATransform3DMakeRotation(_:_:_:_:)`](catransform3dmakerotation(________)~65ff26.md) — Returns a transform that rotates by `angle` radians about the vector `(x, y, z)`.
