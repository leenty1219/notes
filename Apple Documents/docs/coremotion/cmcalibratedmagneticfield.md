---
title: "CMCalibratedMagneticField"
path: /documentation/coremotion/cmcalibratedmagneticfield
url: https://developer.apple.com/documentation/coremotion/cmcalibratedmagneticfield
kind: struct
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMCalibratedMagneticField

*Structure*

Calibrated magnetic field data and an estimate of the accuracy of the calibration.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
struct CMCalibratedMagneticField
```

## Topics

### Initializers

- [`init()`](cmcalibratedmagneticfield/init().md) — Initializes the magnetic field to a set of default values.
- [`init(field:accuracy:)`](cmcalibratedmagneticfield/init(field_accuracy_)~f10607.md) — Initializes the magnetic field to the specified set of values.

### Accessing the Field Values

- [`field`](cmcalibratedmagneticfield/field.md) — A structure containing 3-axis calibrated magnetic field data. See the description of the [`CMMagneticField`](cmmagneticfield.md) structure.
- [`accuracy`](cmcalibratedmagneticfield/accuracy.md) — An enum-constant value that indicates the accuracy of the magnetic field estimate. See [`CMMagneticFieldCalibrationAccuracy`](cmmagneticfieldcalibrationaccuracy.md).

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Getting the Calibrated Magnetic Field

- [`magneticField`](cmdevicemotion/magneticfield.md) — Returns the magnetic field vector with respect to the device.
- [`CMMagneticFieldCalibrationAccuracy`](cmmagneticfieldcalibrationaccuracy.md) — Indicates the calibration accuracy of a magnetic field estimate
