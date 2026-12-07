---
title: "CMQuaternion"
path: /documentation/coremotion/cmquaternion
url: https://developer.apple.com/documentation/coremotion/cmquaternion
kind: struct
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMQuaternion

*Structure*

The type for a quaternion representing a measurement of attitude.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
struct CMQuaternion
```

## Overview

A quaternion offers a way to parameterize attitude. If `q` is an instance of `CMQuaternion`, mathematically it represents the following unit quaternion: `q.x*i + q.y*j + q.z*k + q.w`. A unit quaternion represents a rotation of theta radians about the unit vector `{x,y,z}`, and `{q.x, q.y, q.z, q.w}` satisfies the following:

```objc
q.x = x * sin(theta / 2)
q.y = y * sin(theta / 2)
q.z = z * sin(theta / 2)
q.w = cos(theta / 2)
```

## Topics

### Initializing the Quaternion

- [`init()`](cmquaternion/init().md)
- [`init(x:y:z:w:)`](cmquaternion/init(x_y_z_w_)~77a1c9.md)

### Getting the Quaternion Values

- [`w`](cmquaternion/w.md) — The value for the w axis.
- [`x`](cmquaternion/x.md) — The value for the x axis.
- [`y`](cmquaternion/y.md) — The value for the y axis.
- [`z`](cmquaternion/z.md) — The value for the z axis.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Getting a Mathematical Representation of Attitude as a Quaternion

- [`quaternion`](cmattitude/quaternion.md) — Returns a quaternion representing the device’s attitude.
