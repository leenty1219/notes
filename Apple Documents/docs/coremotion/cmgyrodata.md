---
title: "CMGyroData"
path: /documentation/coremotion/cmgyrodata
url: https://developer.apple.com/documentation/coremotion/cmgyrodata
kind: class
module: Core Motion
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+"
---

# CMGyroData

*Class*

A single measurement of the device’s rotation rate.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 2.0+

```swift
class CMGyroData
```

## Overview

An application receives or samples `CMGyroData` objects at regular intervals after calling the [`startGyroUpdates(to:withHandler:)`](cmmotionmanager/startgyroupdates(to_withhandler_)~2fdd55.md) method or the [`startGyroUpdates()`](cmmotionmanager/startgyroupdates().md) method of the [`CMMotionManager`](cmmotionmanager.md) class.

## Topics

### Getting the Rotation Rate

- [`rotationRate`](cmgyrodata/rotationrate.md) — The rotation rate as measured by the device’s gyroscope.
- [`CMRotationRate`](cmrotationrate.md) — The type of structures representing a measurement of rotation rate.
- [`CMRotationRateData`](cmrotationratedata.md) — A data object that contains a single rotation-rate measurement.
- [`CMRecordedRotationRateData`](cmrecordedrotationratedata.md) — A data object that contains a single rotation-rate measurement at a specific time.

## Relationships

### Inherits From

- [`CMLogItem`](cmlogitem.md) — The base class for all motion-related data objects.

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

### Gyroscopes

- [Getting raw gyroscope events](getting-raw-gyroscope-events.md) — Retrieve data from the onboard gyroscopes.
