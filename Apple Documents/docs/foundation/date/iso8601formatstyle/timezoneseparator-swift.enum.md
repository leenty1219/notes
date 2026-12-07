---
title: "Date.ISO8601FormatStyle.TimeZoneSeparator"
path: /documentation/foundation/date/iso8601formatstyle/timezoneseparator-swift.enum
url: https://developer.apple.com/documentation/foundation/date/iso8601formatstyle/timezoneseparator-swift.enum
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Date.ISO8601FormatStyle.TimeZoneSeparator

*Enumeration*

A type describing the character separating the time and time zone of a date in an ISO 8601 date format.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
enum TimeZoneSeparator
```

## Topics

### Specifying ISO 8601 Format Style Time Zone Separators

- [`Date.ISO8601FormatStyle.TimeZoneSeparator.colon`](timezoneseparator-swift.enum/colon.md) — Specifies a colon character separating the time and time zone in an ISO 8601 date format style.
- [`Date.ISO8601FormatStyle.TimeZoneSeparator.omitted`](timezoneseparator-swift.enum/omitted.md) — Specifies no separator between the time and time zone in an ISO 8601 date format style.

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Supporting Types

- [`Date.ISO8601FormatStyle.DateSeparator`](dateseparator-swift.enum.md) — A type describing the character separating year, month, and day components of a date in an ISO 8601 date format.
- [`Date.ISO8601FormatStyle.DateTimeSeparator`](datetimeseparator-swift.enum.md) — Type describing the character separating the date and time components of a date in an ISO 8601 date format.
- [`Date.ISO8601FormatStyle.TimeSeparator`](timeseparator-swift.enum.md) — Type describing the character separating the time components of a date in an ISO 8601 date format.
