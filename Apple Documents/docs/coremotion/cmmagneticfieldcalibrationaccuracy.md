---
title: "CMMagneticFieldCalibrationAccuracy"
path: /documentation/coremotion/cmmagneticfieldcalibrationaccuracy
url: https://developer.apple.com/documentation/coremotion/cmmagneticfieldcalibrationaccuracy
kind: enum
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMMagneticFieldCalibrationAccuracy

*Enumeration*

Indicates the calibration accuracy of a magnetic field estimate

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
enum CMMagneticFieldCalibrationAccuracy
```

## Overview

One of the `enum` constants of the `CMMagneticFieldCalibrationAccuracy` type is the value of the accuracy field of the [`CMCalibratedMagneticField`](cmcalibratedmagneticfield.md) structure returned from the [`magneticField`](cmdevicemotion/magneticfield.md) property.

## Topics

### Constants

- [`CMMagneticFieldCalibrationAccuracy.uncalibrated`](cmmagneticfieldcalibrationaccuracy/uncalibrated.md) — The magnetic field estimate is not calibrated.
- [`CMMagneticFieldCalibrationAccuracy.low`](cmmagneticfieldcalibrationaccuracy/low.md) — The accuracy of the magnetic field calibration is low.
- [`CMMagneticFieldCalibrationAccuracy.medium`](cmmagneticfieldcalibrationaccuracy/medium.md) — The accuracy of the magnetic field calibration is medium.
- [`CMMagneticFieldCalibrationAccuracy.high`](cmmagneticfieldcalibrationaccuracy/high.md) — The accuracy of the magnetic field calibration is high.

### Initializers

- [`init(rawValue:)`](cmmagneticfieldcalibrationaccuracy/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting the Calibrated Magnetic Field

- [`magneticField`](cmdevicemotion/magneticfield.md) — Returns the magnetic field vector with respect to the device.
- [`CMCalibratedMagneticField`](cmcalibratedmagneticfield.md) — Calibrated magnetic field data and an estimate of the accuracy of the calibration.
