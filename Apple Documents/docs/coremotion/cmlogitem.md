---
title: "CMLogItem"
path: /documentation/coremotion/cmlogitem
url: https://developer.apple.com/documentation/coremotion/cmlogitem
kind: class
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMLogItem

*Class*

The base class for all motion-related data objects.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
class CMLogItem
```

## Overview

The `CMLogItem` class defines a read-only [`timestamp`](cmlogitem/timestamp.md) property that records the time a motion-event measurement was taken.

## Topics

### Getting the Time of the Event

- [`timestamp`](cmlogitem/timestamp.md) — The time when the logged item is valid.

### Initializers

- [`init(coder:)`](cmlogitem/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`CMAbsoluteAltitudeData`](cmabsolutealtitudedata.md) — Data that records a change in absolute altitude.
- [`CMAccelerometerData`](cmaccelerometerdata.md) — A data sample from the device’s three accelerometers.
- [`CMAltitudeData`](cmaltitudedata.md) — Data for a recorded change in altitude.
- [`CMAmbientPressureData`](cmambientpressuredata.md) — A measurement of the ambient pressure and temperature.
- [`CMDeviceMotion`](cmdevicemotion.md) — Encapsulated measurements of the attitude, rotation rate, and acceleration of a device.
- [`CMGyroData`](cmgyrodata.md) — A single measurement of the device’s rotation rate.
- [`CMHighFrequencyHeartRateData`](cmhighfrequencyheartratedata.md) — A class that represents heart rate data collected at 1 Hz.
- [`CMMagnetometerData`](cmmagnetometerdata.md) — Measurements of the Earth’s magnetic field relative to the device.
- [`CMMotionActivity`](cmmotionactivity.md) — The data for a single motion update event.
- [`CMRotationRateData`](cmrotationratedata.md) — A data object that contains a single rotation-rate measurement.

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
