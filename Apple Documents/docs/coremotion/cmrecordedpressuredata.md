---
title: "CMRecordedPressureData"
path: /documentation/coremotion/cmrecordedpressuredata
url: https://developer.apple.com/documentation/coremotion/cmrecordedpressuredata
kind: class
module: Core Motion
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, watchOS 5.0+"
---

# CMRecordedPressureData

*Class*

A recorded measurement of pressure data.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, watchOS 5.0+

```swift
class CMRecordedPressureData
```

## Overview

Use SensorKit’s [`ambientPressure`](../sensorkit/srsensor/ambientpressure.md) sensor to read ambient pressure data.

## Topics

### Instance Properties

- [`identifier`](cmrecordedpressuredata/identifier.md) — A value that uniquely identifies this measurement.
- [`startDate`](cmrecordedpressuredata/startdate.md) — The time and date when the system recorded the measurement.

## Relationships

### Inherits From

- [`CMAmbientPressureData`](cmambientpressuredata.md) — A measurement of the ambient pressure and temperature.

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

### Ambient pressure

- [`CMAmbientPressureData`](cmambientpressuredata.md) — A measurement of the ambient pressure and temperature.
