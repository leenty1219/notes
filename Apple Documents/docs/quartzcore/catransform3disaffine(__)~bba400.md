---
title: "CATransform3DIsAffine(_:)"
path: /documentation/quartzcore/catransform3disaffine(_:)
url: https://developer.apple.com/documentation/quartzcore/catransform3disaffine(_:)
kind: func
module: Core Animation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+"
---

# CATransform3DIsAffine(_:)

*Function*

Returns a Boolean value that indicates whether a transform can be exactly represented by an affine transform.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+

```swift
func CATransform3DIsAffine(_ t: CATransform3D) -> Bool
```

## Discussion

Returns [`true`](../swift/true.md) if `t` can be exactly represented by an affine transform.

## See Also

### Determining Transform Properties

- [`CATransform3DIsIdentity(_:)`](catransform3disidentity(__)~a0bcd0.md) — Returns a Boolean value that indicates whether the transform is the identity transform.
- [`CATransform3DEqualToTransform(_:_:)`](catransform3dequaltotransform(____)~3de450.md) — Returns a Boolean value that indicates whether the two transforms are exactly equal.
