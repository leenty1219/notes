---
title: "CMAltitudeData"
path: /documentation/coremotion/cmaltitudedata
url: https://developer.apple.com/documentation/coremotion/cmaltitudedata
kind: class
module: Core Motion
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, watchOS 2.0+"
---

# CMAltitudeData

*Class*

Data for a recorded change in altitude.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, watchOS 2.0+

```swift
class CMAltitudeData
```

## Overview

You do not create instances of this class directly. When you want to receive altimeter changes, create an instance of the [`CMAltimeter`](cmaltimeter.md) class and use that object to query for events or to start the delivery of events. The altimeter object creates new instances of this class at appropriate times and delivers them to the handler you specify.

## Topics

### Getting the Altitude Data

- [`relativeAltitude`](cmaltitudedata/relativealtitude.md) — The change in altitude (in meters) since the first reported event.
- [`pressure`](cmaltitudedata/pressure.md) — The recorded pressure, in kilopascals.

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
- [`CMAbsoluteAltitudeData`](cmabsolutealtitudedata.md) — Data that records a change in absolute altitude.
