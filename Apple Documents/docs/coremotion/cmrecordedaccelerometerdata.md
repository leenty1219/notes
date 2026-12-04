---
title: "CMRecordedAccelerometerData"
path: /documentation/coremotion/cmrecordedaccelerometerdata
url: https://developer.apple.com/documentation/coremotion/cmrecordedaccelerometerdata
kind: class
module: Core Motion
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+"
---

# CMRecordedAccelerometerData

*Class*

A single piece of accelerometer data that was recorded by the device.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, visionOS 1.0+, watchOS 2.0+

```swift
class CMRecordedAccelerometerData
```

## Overview

You do not create instances of this class directly. Instead, you use a [`CMSensorRecorder`](cmsensorrecorder.md) object to retrieve already recorded data from the system.

## Topics

### Getting the Accelerometer Data

- [`startDate`](cmrecordedaccelerometerdata/startdate.md) — The wall clock time when the sensor sample was recorded.
- [`identifier`](cmrecordedaccelerometerdata/identifier.md) — The unique identifier for the accelerometer data.

## Relationships

### Inherits From

- [`CMAccelerometerData`](cmaccelerometerdata.md) — A data sample from the device’s three accelerometers.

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
- [`CMAccelerometerData`](cmaccelerometerdata.md) — A data sample from the device’s three accelerometers.
- [`CMSensorRecorder`](cmsensorrecorder.md) — An object that gathers and retrieves accelerometer data from a device.
- [`CMSensorDataList`](cmsensordatalist.md) — A list of the accelerometer data recorded by the system.
