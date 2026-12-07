---
title: "Date.FormatStyle.Attributed"
path: /documentation/foundation/date/formatstyle/attributed-swift.struct
url: https://developer.apple.com/documentation/foundation/date/formatstyle/attributed-swift.struct
kind: struct
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# Date.FormatStyle.Attributed

*Structure*

The type preserving attributed variant of this style.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
@dynamicMemberLookup struct Attributed
```

## Overview

This style attributes the formatted date with the `AttributeScopes.FoundationAttributes.DateFormatFieldAttribute`.

## Topics

### Instance Methods

- [`day(_:)`](attributed-swift.struct/day(__)~696d9b.md) — Change the representation of the day of the month in the format.
- [`dayOfYear(_:)`](attributed-swift.struct/dayofyear(__)~16d53b.md) — Change the representation of the day of the year in the format.
- [`era(_:)`](attributed-swift.struct/era(__)~b189f1.md) — Change the representation of the era in the format.
- [`format(_:)`](attributed-swift.struct/format(__)~201f7f.md)
- [`hour(_:)`](attributed-swift.struct/hour(__)~29ee5f.md) — Change the representation of the hour in the format.
- [`locale(_:)`](attributed-swift.struct/locale(__)~845ef4.md)
- [`minute(_:)`](attributed-swift.struct/minute(__)~8c3127.md) — Change the representation of the minute in the format.
- [`month(_:)`](attributed-swift.struct/month(__)~fd0916.md) — Change the representation of the month in the format.
- [`quarter(_:)`](attributed-swift.struct/quarter(__)~335f9b.md) — Change the representation of the quarter in the format.
- [`second(_:)`](attributed-swift.struct/second(__)~079b20.md) — Change the representation of the second in the format.
- [`secondFraction(_:)`](attributed-swift.struct/secondfraction(__)~83e420.md) — Change the representation of the second fraction in the format.
- [`timeZone(_:)`](attributed-swift.struct/timezone(__)~709003.md) — Change the representation of the time zone in the format.
- [`week(_:)`](attributed-swift.struct/week(__)~194973.md) — Change the representation of the week in the format.
- [`weekday(_:)`](attributed-swift.struct/weekday(__)~eb766e.md) — Change the representation of the weekday in the format.
- [`year(_:)`](attributed-swift.struct/year(__)~1fdd11.md) — Change the representation of the year in the format.

### Subscripts

- [`subscript(dynamicMember:)`](attributed-swift.struct/subscript(dynamicmember_)-5y393~233d3f.md)
- [`subscript(dynamicMember:)`](attributed-swift.struct/subscript(dynamicmember_)-8es0v~6b2f22.md)

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`DiscreteFormatStyle`](../../discreteformatstyle.md) — A format style that transforms a continuous input into a discrete output and provides information about its discretization boundaries.
- [`Encodable`](../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`FormatStyle`](../../formatstyle.md) — A type that converts a given data type into a representation in another type, such as a string.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
