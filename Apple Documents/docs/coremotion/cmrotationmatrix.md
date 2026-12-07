---
title: "CMRotationMatrix"
path: /documentation/coremotion/cmrotationmatrix
url: https://developer.apple.com/documentation/coremotion/cmrotationmatrix
kind: struct
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMRotationMatrix

*Structure*

The type of a structure representing a rotation matrix.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
struct CMRotationMatrix
```

## Topics

### Fields

- [`m11`](cmrotationmatrix/m11.md)
- [`m12`](cmrotationmatrix/m12.md)
- [`m13`](cmrotationmatrix/m13.md)
- [`m21`](cmrotationmatrix/m21.md)
- [`m22`](cmrotationmatrix/m22.md)
- [`m23`](cmrotationmatrix/m23.md)
- [`m31`](cmrotationmatrix/m31.md)
- [`m32`](cmrotationmatrix/m32.md)
- [`m33`](cmrotationmatrix/m33.md)

### Initializers

- [`init()`](cmrotationmatrix/init().md)
- [`init(m11:m12:m13:m21:m22:m23:m31:m32:m33:)`](cmrotationmatrix/init(m11_m12_m13_m21_m22_m23_m31_m32_m33_)~015716.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Getting a Mathematical Representation of Attitude as a Rotation Matrix

- [`rotationMatrix`](cmattitude/rotationmatrix.md) — Returns a rotation matrix representing the device’s attitude.
