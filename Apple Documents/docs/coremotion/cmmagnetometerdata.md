---
title: "CMMagnetometerData"
path: /documentation/coremotion/cmmagnetometerdata
url: https://developer.apple.com/documentation/coremotion/cmmagnetometerdata
kind: class
module: Core Motion
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+"
---

# CMMagnetometerData

*Class*

Measurements of the Earth’s magnetic field relative to the device.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.15+, watchOS 2.0+

```swift
class CMMagnetometerData
```

## Overview

Your application can obtain samples of magnetometer measurements, as represented by instances of this class, from the block handler of the [`startMagnetometerUpdates(to:withHandler:)`](cmmotionmanager/startmagnetometerupdates(to_withhandler_)~7b423c.md) method or from the [`magnetometerData`](cmmotionmanager/magnetometerdata.md) property of the `CMMotionManager` class.

> **Note**
>
>  The [`magnetometerData`](cmmotionmanager/magnetometerdata.md) property of `CMMotionManager` provides a non-`nil` value only if you have called the `startMagnetometerUpdates()` method or the [`startMagnetometerUpdates(to:withHandler:)`](cmmotionmanager/startmagnetometerupdates(to_withhandler_)~7b423c.md) method to start magnetometer updates.

## Topics

### Getting the Field Strength

- [`magneticField`](cmmagnetometerdata/magneticfield.md) — Returns the magnetic field measured by the magnetometer.
- [`CMMagneticField`](cmmagneticfield.md) — A structure containing 3-axis magnetometer data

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
