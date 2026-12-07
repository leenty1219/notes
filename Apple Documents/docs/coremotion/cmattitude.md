---
title: "CMAttitude"
path: /documentation/coremotion/cmattitude
url: https://developer.apple.com/documentation/coremotion/cmattitude
kind: class
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMAttitude

*Class*

The device’s orientation relative to a known frame of reference at a point in time.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
class CMAttitude
```

## Overview

The `CMAttitude` class offers three different mathematical representations of attitude: a rotation matrix, a quaternion, and Euler angles (roll, pitch, and yaw values). You access `CMAttitude` objects through the attitude property of each [`CMDeviceMotion`](cmdevicemotion.md) objects passed to an application. An application starts receiving these device-motion objects as a result of calling the [`startDeviceMotionUpdates(using:to:withHandler:)`](cmmotionmanager/startdevicemotionupdates(using_to_withhandler_)~d00b7b.md) method, the [`startDeviceMotionUpdates(to:withHandler:)`](cmmotionmanager/startdevicemotionupdates(to_withhandler_)~644de1.md) method, the [`startDeviceMotionUpdates(using:)`](cmmotionmanager/startdevicemotionupdates(using_)~a7aac2.md) method, or the [`startDeviceMotionUpdates()`](cmmotionmanager/startdevicemotionupdates().md) method of the [`CMMotionManager`](cmmotionmanager.md) class.

> **Note**
>
>  Core Motion outputs a direction cosine matrix (DCM)—basically a rotation from the last “old” orientation to the new orientation of the device.

## Topics

### Getting a Mathematical Representation of Attitude as Euler Angles

- [`roll`](cmattitude/roll.md) — The roll of the device, in radians.
- [`pitch`](cmattitude/pitch.md) — The pitch of the device, in radians.
- [`yaw`](cmattitude/yaw.md) — The yaw of the device, in radians.

### Getting a Mathematical Representation of Attitude as a Rotation Matrix

- [`rotationMatrix`](cmattitude/rotationmatrix.md) — Returns a rotation matrix representing the device’s attitude.
- [`CMRotationMatrix`](cmrotationmatrix.md) — The type of a structure representing a rotation matrix.

### Getting a Mathematical Representation of Attitude as a Quaternion

- [`quaternion`](cmattitude/quaternion.md) — Returns a quaternion representing the device’s attitude.
- [`CMQuaternion`](cmquaternion.md) — The type for a quaternion representing a measurement of attitude.

### Obtaining the Change in Attitude

- [`multiply(byInverseOf:)`](cmattitude/multiply(byinverseof_)~6e94d5.md) — Yields the change in attitude given a specific attitude.

### Initializers

- [`init(coder:)`](cmattitude/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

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
- [`CMDeviceMotion`](cmdevicemotion.md) — Encapsulated measurements of the attitude, rotation rate, and acceleration of a device.
- [`CMAttitudeReferenceFrame`](cmattitudereferenceframe.md) — Constants that indicate the frame of reference for attitude-related motion data.
- [`CMHeadphoneMotionManager`](cmheadphonemotionmanager.md) — An object that starts and manages headphone motion services.
- [`CMBodyIdentifiable`](cmbodyidentifiable.md) — A type that identifies a physical body or view for device-motion calculations.
