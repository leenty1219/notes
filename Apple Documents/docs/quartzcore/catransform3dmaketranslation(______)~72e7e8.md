---
title: "CATransform3DMakeTranslation(_:_:_:)"
path: /documentation/quartzcore/catransform3dmaketranslation(_:_:_:)
url: https://developer.apple.com/documentation/quartzcore/catransform3dmaketranslation(_:_:_:)
kind: func
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CATransform3DMakeTranslation(_:_:_:)

*Function*

Returns a transform that translates by `(tx, ty, tz)`.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func CATransform3DMakeTranslation(_ tx: CGFloat, _ ty: CGFloat, _ tz: CGFloat) -> CATransform3D
```

## Discussion

`t =  [1 0 0 0; 0 1 0 0; 0 0 1 0; tx ty tz 1].`

## See Also

### Creating Transforms

- [`CATransform3DMakeScale(_:_:_:)`](catransform3dmakescale(______)~4d327d.md) — Returns a transform that scales by `(sx, sy, sz)`.
- [`CATransform3DMakeRotation(_:_:_:_:)`](catransform3dmakerotation(________)~65ff26.md) — Returns a transform that rotates by `angle` radians about the vector `(x, y, z)`.
