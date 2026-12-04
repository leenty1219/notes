---
title: "rotationMatrix"
path: /documentation/coremotion/cmattitude/rotationmatrix
url: https://developer.apple.com/documentation/coremotion/cmattitude/rotationmatrix
kind: property
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# rotationMatrix

*Instance Property*

Returns a rotation matrix representing the device’s attitude.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
var rotationMatrix: CMRotationMatrix { get }
```

## Discussion

A rotation matrix in linear algebra describes the rotation of a body in three-dimensional Euclidean space.

## See Also

### Related Documentation

- [`quaternion`](quaternion.md) — Returns a quaternion representing the device’s attitude.

### Getting a Mathematical Representation of Attitude as a Rotation Matrix

- [`CMRotationMatrix`](../cmrotationmatrix.md) — The type of a structure representing a rotation matrix.
