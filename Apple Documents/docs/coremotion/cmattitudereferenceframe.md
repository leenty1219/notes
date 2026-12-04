---
title: "CMAttitudeReferenceFrame"
path: /documentation/coremotion/cmattitudereferenceframe
url: https://developer.apple.com/documentation/coremotion/cmattitudereferenceframe
kind: struct
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMAttitudeReferenceFrame

*Structure*

Constants that indicate the frame of reference for attitude-related motion data.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
struct CMAttitudeReferenceFrame
```

## Overview

When you start a service that reports the device’s attitude in three-dimensional space, Core Motion establishes a frame of reference for reporting pitch, roll, and yaw values. All subsequent data values specify the device attitude relative to this frame of reference. To get a list of the currently available reference frames for the current device, call the [`availableAttitudeReferenceFrames()`](cmmotionmanager/availableattitudereferenceframes().md) class method.

When starting services, it’s your responsibility to specify a reference frame that’s available on the current device. Services that don’t let you specify a reference frame explicitly rely on the value in the [`attitudeReferenceFrame`](cmmotionmanager/attitudereferenceframe.md) property of [`CMMotionManager`](cmmotionmanager.md).

## Topics

### Getting the reference frames

- [`xArbitraryZVertical`](cmattitudereferenceframe/xarbitraryzvertical.md) — A reference frame where the Z axis is vertical and the X axis points in an arbitrary direction in the horizontal plane.
- [`xArbitraryCorrectedZVertical`](cmattitudereferenceframe/xarbitrarycorrectedzvertical.md) — A reference frame where the Z axis is vertical and has improved rotation accuracy, and the X axis points in an arbitrary direction in the horizontal plane.
- [`xMagneticNorthZVertical`](cmattitudereferenceframe/xmagneticnorthzvertical.md) — A reference frame where the Z axis is vertical and the X axis points to the magnetic north pole.
- [`xTrueNorthZVertical`](cmattitudereferenceframe/xtruenorthzvertical.md) — A reference frame where the Z axis is vertical and the X axis points to the geographic north pole.

### Initializers

- [`init(rawValue:)`](cmattitudereferenceframe/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Device motion

- [Getting processed device-motion data](getting-processed-device-motion-data.md) — Retrieve motion data that the system processed to remove environmental bias, such as the effects of gravity.
- [`CMDeviceMotion`](cmdevicemotion.md) — Encapsulated measurements of the attitude, rotation rate, and acceleration of a device.
- [`CMAttitude`](cmattitude.md) — The device’s orientation relative to a known frame of reference at a point in time.
- [`CMHeadphoneMotionManager`](cmheadphonemotionmanager.md) — An object that starts and manages headphone motion services.
- [`CMBodyIdentifiable`](cmbodyidentifiable.md) — A type that identifies a physical body or view for device-motion calculations.
