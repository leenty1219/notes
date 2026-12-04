---
title: "CATransform3DEqualToTransform(_:_:)"
path: /documentation/quartzcore/catransform3dequaltotransform(_:_:)
url: https://developer.apple.com/documentation/quartzcore/catransform3dequaltotransform(_:_:)
kind: func
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CATransform3DEqualToTransform(_:_:)

*Function*

Returns a Boolean value that indicates whether the two transforms are exactly equal.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func CATransform3DEqualToTransform(_ a: CATransform3D, _ b: CATransform3D) -> Bool
```

## Return Value

[`true`](../swift/true.md) if `a` and `b` are exactly equal, otherwise [`false`](../swift/false.md).

## See Also

### Determining Transform Properties

- [`CATransform3DIsAffine(_:)`](catransform3disaffine(__)~bba400.md) — Returns a Boolean value that indicates whether a transform can be exactly represented by an affine transform.
- [`CATransform3DIsIdentity(_:)`](catransform3disidentity(__)~a0bcd0.md) — Returns a Boolean value that indicates whether the transform is the identity transform.
