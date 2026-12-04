---
title: "quaternion"
path: /documentation/coremotion/cmattitude/quaternion
url: https://developer.apple.com/documentation/coremotion/cmattitude/quaternion
kind: property
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# quaternion

*Instance Property*

Returns a quaternion representing the device’s attitude.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
var quaternion: CMQuaternion { get }
```

## Discussion

See the discussion of the [`CMQuaternion`](../cmquaternion.md) type in “Constants” for further information.

## See Also

### Related Documentation

- [`rotationMatrix`](rotationmatrix.md) — Returns a rotation matrix representing the device’s attitude.

### Getting a Mathematical Representation of Attitude as a Quaternion

- [`CMQuaternion`](../cmquaternion.md) — The type for a quaternion representing a measurement of attitude.
