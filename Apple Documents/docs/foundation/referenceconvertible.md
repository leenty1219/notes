---
title: "ReferenceConvertible"
path: /documentation/foundation/referenceconvertible
url: https://developer.apple.com/documentation/foundation/referenceconvertible
kind: protocol
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# ReferenceConvertible

*Protocol*

A decoration applied to types that are backed by a Foundation reference type.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol ReferenceConvertible : CustomDebugStringConvertible, CustomStringConvertible, Hashable, _ObjectiveCBridgeable
```

## Overview

All `ReferenceConvertible` types are hashable, equatable, and provide description functions.

> **Warning**
>
>  Don’t create new conformances to this protocol. `ReferenceConvertible` only supports types provided by the SDK.

## Topics

### Supporting types

- [`ReferenceType`](referenceconvertible/referencetype.md)

## Relationships

### Inherits From

- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

### Conforming Types

- [`AffineTransform`](affinetransform.md) — A graphics coordinate transformation.
- [`Calendar`](calendar.md) — A definition of the relationships between calendar units and absolute points in time, providing features for calculation and comparison of dates.
- [`CharacterSet`](characterset.md) — A set of Unicode character values for use in search operations.
- [`Data`](data.md) — A byte buffer in memory.
- [`Date`](date.md) — A specific point in time, independent of any calendar or time zone.
- [`DateComponents`](datecomponents.md) — A date or time specified in terms of units (such as year, month, day, hour, and minute) to be evaluated in a calendar system and time zone.
- [`DateInterval`](dateinterval.md) — The span of time between a specific start date and end date.
- [`IndexPath`](indexpath.md) — A list of indexes that together represent the path to a specific location in a tree of nested arrays.
- [`IndexSet`](indexset.md) — A collection of unique integer values that represent the indexes of elements in another collection.
- [`Locale`](locale.md) — Information about linguistic, cultural, and technological conventions for use in formatting data for presentation.
- [`Measurement`](measurement.md) — A numeric quantity labeled with a unit of measure, with support for unit conversion and unit-aware calculations.
- [`Notification`](notification.md) — A container for information broadcast through a notification center to all registered observers.
- [`PersonNameComponents`](personnamecomponents.md) — The separate parts of a person’s name, allowing locale-aware formatting.
- [`TimeZone`](timezone.md) — Information about standard time conventions associated with a specific geopolitical region.
- [`URL`](url.md) — A value that identifies the location of a resource, such as an item on a remote server or the path to a local file.
- [`URLComponents`](urlcomponents.md) — A structure that parses URLs into and constructs URLs from their constituent parts.
- [`URLQueryItem`](urlqueryitem.md) — A single name-value pair from the query portion of a URL.
- [`URLRequest`](urlrequest.md) — A URL load request that is independent of protocol or URL scheme.
- [`UUID`](uuid.md) — A universally unique value to identify types, interfaces, and other items.

## See Also

### Swift Support

- [Classes Bridged to Swift Standard Library Value Types](classes-bridged-to-swift-standard-library-value-types.md) — Use bridged reference types when you need reference semantics or Foundation-specific behavior.
