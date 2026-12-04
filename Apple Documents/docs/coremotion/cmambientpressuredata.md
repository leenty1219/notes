---
title: "CMAmbientPressureData"
path: /documentation/coremotion/cmambientpressuredata
url: https://developer.apple.com/documentation/coremotion/cmambientpressuredata
kind: class
module: Core Motion
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 3.0+"
---

# CMAmbientPressureData

*Class*

A measurement of the ambient pressure and temperature.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.15+, visionOS 1.0+, watchOS 3.0+

```swift
class CMAmbientPressureData
```

## Topics

### Accessing the data

- [`pressure`](cmambientpressuredata/pressure.md) — The ambient pressure.
- [`temperature`](cmambientpressuredata/temperature.md) — The temperature.

## Relationships

### Inherits From

- [`CMLogItem`](cmlogitem.md) — The base class for all motion-related data objects.

### Inherited By

- [`CMRecordedPressureData`](cmrecordedpressuredata.md) — A recorded measurement of pressure data.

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

- [`CMRecordedPressureData`](cmrecordedpressuredata.md) — A recorded measurement of pressure data.
