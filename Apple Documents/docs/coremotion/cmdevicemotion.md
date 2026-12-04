---
title: "CMDeviceMotion"
path: /documentation/coremotion/cmdevicemotion
url: https://developer.apple.com/documentation/coremotion/cmdevicemotion
kind: class
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMDeviceMotion

*Class*

Encapsulated measurements of the attitude, rotation rate, and acceleration of a device.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
class CMDeviceMotion
```

## Overview

An application receives or samples `CMDeviceMotion` objects at regular intervals after calling the [`startDeviceMotionUpdates(using:to:withHandler:)`](cmmotionmanager/startdevicemotionupdates(using_to_withhandler_)~d00b7b.md) method, the [`startDeviceMotionUpdates(to:withHandler:)`](cmmotionmanager/startdevicemotionupdates(to_withhandler_)~644de1.md) method, the [`startDeviceMotionUpdates(using:)`](cmmotionmanager/startdevicemotionupdates(using_)~a7aac2.md) method, or the [`startDeviceMotionUpdates()`](cmmotionmanager/startdevicemotionupdates().md) method of the [`CMMotionManager`](cmmotionmanager.md) class.

The accelerometer measures the sum of two acceleration vectors: gravity and user acceleration. User acceleration is the acceleration that the user imparts to the device. Because Core Motion is able to track a device’s attitude using both the gyroscope and the accelerometer, it can differentiate between gravity and user acceleration. A `CMDeviceMotion` object provides both measurements in the [`gravity`](cmdevicemotion/gravity.md) and [`userAcceleration`](cmdevicemotion/useracceleration.md) properties.

## Topics

### Getting Attitude and Rotation Rate

- [`attitude`](cmdevicemotion/attitude.md) — The attitude of the device.
- [`rotationRate`](cmdevicemotion/rotationrate.md) — The rotation rate of the device.

### Getting Acceleration Data

- [`gravity`](cmdevicemotion/gravity.md) — The gravity acceleration vector expressed in the device’s reference frame.
- [`userAcceleration`](cmdevicemotion/useracceleration.md) — The acceleration that the user is giving to the device.

### Getting the Calibrated Magnetic Field

- [`magneticField`](cmdevicemotion/magneticfield.md) — Returns the magnetic field vector with respect to the device.
- [`CMCalibratedMagneticField`](cmcalibratedmagneticfield.md) — Calibrated magnetic field data and an estimate of the accuracy of the calibration.
- [`CMMagneticFieldCalibrationAccuracy`](cmmagneticfieldcalibrationaccuracy.md) — Indicates the calibration accuracy of a magnetic field estimate

### Getting the Heading

- [`heading`](cmdevicemotion/heading.md) — The heading angle (measured in degrees) relative to the current reference frame.

### Getting the Sensor Location

- [`sensorLocation`](cmdevicemotion/sensorlocation-swift.property.md) — The location of the sensors that compute the device-motion data.
- [`CMDeviceMotion.SensorLocation`](cmdevicemotion/sensorlocation-swift.enum.md) — Defines the device’s sensor locations.

### Instance Properties

- [`headingAccuracy`](cmdevicemotion/headingaccuracy.md)

## Relationships

### Inherits From

- [`CMLogItem`](cmlogitem.md) — The base class for all motion-related data objects.

### Inherited By

- [`CMRecordedDeviceMotion`](cmrecordeddevicemotion.md)

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.

## See Also

### Device motion

- [Getting processed device-motion data](getting-processed-device-motion-data.md) — Retrieve motion data that the system processed to remove environmental bias, such as the effects of gravity.
- [`CMAttitude`](cmattitude.md) — The device’s orientation relative to a known frame of reference at a point in time.
- [`CMAttitudeReferenceFrame`](cmattitudereferenceframe.md) — Constants that indicate the frame of reference for attitude-related motion data.
- [`CMHeadphoneMotionManager`](cmheadphonemotionmanager.md) — An object that starts and manages headphone motion services.
- [`CMBodyIdentifiable`](cmbodyidentifiable.md) — A type that identifies a physical body or view for device-motion calculations.
