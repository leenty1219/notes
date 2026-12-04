---
title: "CMAccelerometerData"
path: /documentation/coremotion/cmaccelerometerdata
url: https://developer.apple.com/documentation/coremotion/cmaccelerometerdata
kind: class
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMAccelerometerData

*Class*

A data sample from the device’s three accelerometers.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
class CMAccelerometerData
```

## Overview

An application accesses `CMAccelerometerData` objects through the block handler specified as the last parameter of the [`startAccelerometerUpdates(to:withHandler:)`](cmmotionmanager/startaccelerometerupdates(to_withhandler_)~db1c0f.md) method and through the [`accelerometerData`](cmmotionmanager/accelerometerdata.md) property, both declared by the `CMMotionManager` class. The superclass of `CMAccelerometerData`, [`CMLogItem`](cmlogitem.md), defines a [`timestamp`](cmlogitem/timestamp.md) property that records when the acceleration measurement was taken.

## Topics

### Accessing Accelerometer Data

- [`acceleration`](cmaccelerometerdata/acceleration.md) — The acceleration measured by the accelerometer.
- [`CMAcceleration`](cmacceleration.md) — The type of a structure containing 3-axis acceleration values.

## Relationships

### Inherits From

- [`CMLogItem`](cmlogitem.md) — The base class for all motion-related data objects.

### Inherited By

- [`CMRecordedAccelerometerData`](cmrecordedaccelerometerdata.md) — A single piece of accelerometer data that was recorded by the device.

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

### Accelerometers

- [Getting raw accelerometer events](getting-raw-accelerometer-events.md) — Retrieve data from the onboard accelerometers.
- [`CMRecordedAccelerometerData`](cmrecordedaccelerometerdata.md) — A single piece of accelerometer data that was recorded by the device.
- [`CMSensorRecorder`](cmsensorrecorder.md) — An object that gathers and retrieves accelerometer data from a device.
- [`CMSensorDataList`](cmsensordatalist.md) — A list of the accelerometer data recorded by the system.
