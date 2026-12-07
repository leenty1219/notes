---
title: "CMMagneticField"
path: /documentation/coremotion/cmmagneticfield
url: https://developer.apple.com/documentation/coremotion/cmmagneticfield
kind: struct
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMMagneticField

*Structure*

A structure containing 3-axis magnetometer data

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
struct CMMagneticField
```

## Topics

### Getting the Field Values

- [`x`](cmmagneticfield/x.md) — X-axis magnetic field in microteslas.
- [`y`](cmmagneticfield/y.md) — Y-axis magnetic field in microteslas.
- [`z`](cmmagneticfield/z.md) — Z-axis magnetic field in microteslas.

### Initializers

- [`init()`](cmmagneticfield/init().md)
- [`init(x:y:z:)`](cmmagneticfield/init(x_y_z_)~aa86f1.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Getting the Field Strength

- [`magneticField`](cmmagnetometerdata/magneticfield.md) — Returns the magnetic field measured by the magnetometer.
