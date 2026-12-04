---
title: "Locale.Weekday"
path: /documentation/foundation/locale/weekday
url: https://developer.apple.com/documentation/foundation/locale/weekday
kind: enum
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# Locale.Weekday

*Enumeration*

A type that represents weekdays, used for indicating a locale’s first day of the week.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
enum Weekday
```

## Topics

### Using defined weekdays

- [`Locale.Weekday.monday`](weekday/monday.md) — The weekday enumeration value for Monday.
- [`Locale.Weekday.tuesday`](weekday/tuesday.md) — The weekday enumeration value for Tuesday.
- [`Locale.Weekday.wednesday`](weekday/wednesday.md) — The weekday enumeration value for Wednesday.
- [`Locale.Weekday.thursday`](weekday/thursday.md) — The weekday enumeration value for Thursday.
- [`Locale.Weekday.friday`](weekday/friday.md) — The weekday enumeration value for Friday.
- [`Locale.Weekday.saturday`](weekday/saturday.md) — The weekday enumeration value for Saturday.
- [`Locale.Weekday.sunday`](weekday/sunday.md) — The weekday enumeration value for Sunday.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting date and time components

- [`firstDayOfWeek`](firstdayofweek.md) — The first day of the week as represented by this locale.
- [`hourCycle`](hourcycle-swift.property.md) — The hour cycle used by the locale, like one-to-twelve or zero-to-twenty-three.
- [`Locale.HourCycle`](hourcycle-swift.enum.md) — A type that represents the hour cycle used in a locale, like one-to-twelve or zero-to-twenty-three.
- [`timeZone`](timezone.md) — The time zone associated with the locale, if any.
