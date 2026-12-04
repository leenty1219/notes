---
title: "CMAbsoluteAltitudeData"
path: /documentation/coremotion/cmabsolutealtitudedata
url: https://developer.apple.com/documentation/coremotion/cmabsolutealtitudedata
kind: class
module: Core Motion
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# CMAbsoluteAltitudeData

*Class*

Data that records a change in absolute altitude.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
class CMAbsoluteAltitudeData
```

## Overview

Absolute altitude is only available on iPhone 12 and later and Apple Watch 6 or SE and later.

## Topics

### Accessing Altitude Data

- [`altitude`](cmabsolutealtitudedata/altitude.md) — The absolute altitude of the device relative to sea level, measured in meters.
- [`accuracy`](cmabsolutealtitudedata/accuracy.md) — The estimated uncertainty of the altimeter in meters, based on one standard deviation.
- [`precision`](cmabsolutealtitudedata/precision.md) — The recommended resolution for the altitude, in meters.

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

### Altitude data

- [`CMAltimeter`](cmaltimeter.md) — An object that initiates the delivery of altitude-related changes.
- [`CMAltitudeData`](cmaltitudedata.md) — Data for a recorded change in altitude.
