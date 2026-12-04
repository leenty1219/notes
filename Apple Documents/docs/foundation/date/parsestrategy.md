---
title: "Date.ParseStrategy"
path: /documentation/foundation/date/parsestrategy
url: https://developer.apple.com/documentation/foundation/date/parsestrategy
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Date.ParseStrategy

*Structure*

Options for parsing string representations of dates to create a `Date` instance.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct ParseStrategy
```

## Topics

### Initializers

- [`init(format:locale:timeZone:calendar:isLenient:twoDigitStartDate:)`](parsestrategy/init(format_locale_timezone_calendar_islenient_twodigitstartdate_)~9b3333.md) — Creates a new `ParseStrategy` with the given configurations.

### Instance Properties

- [`calendar`](parsestrategy/calendar.md) — The calendar to use when parsing date strings and creating the date.
- [`format`](parsestrategy/format.md) — The string representation of the fixed format conforming to Unicode Technical Standard #35.
- [`isLenient`](parsestrategy/islenient.md) — Indicates whether to use heuristics when parsing the representation.
- [`locale`](parsestrategy/locale.md) — The locale to use when parsing date strings with the specified format. Use system locale if unspecified.
- [`timeZone`](parsestrategy/timezone.md) — The time zone to use for creating the date.
- [`twoDigitStartDate`](parsestrategy/twodigitstartdate.md) — The earliest date that can be denoted by a two-digit year specifier.

### Default Implementations

- [CustomConsumingRegexComponent Implementations](parsestrategy/customconsumingregexcomponent-implementations.md)
- [ParseStrategy Implementations](parsestrategy/parsestrategy-implementations.md)
- [RegexComponent Implementations](parsestrategy/regexcomponent-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomConsumingRegexComponent`](../../swift/customconsumingregexcomponent.md)
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`ParseStrategy`](../parsestrategy.md) — A type that parses an input representation, such as a formatted string, into a provided data type.
- [`RegexComponent`](../../swift/regexcomponent.md) — A type that represents a regular expression.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Parsing Dates

- [`parse(_:)`](formatstyle/parse(__)~b66df8.md) — Parses a string into a date.
- [`parseStrategy`](formatstyle/parsestrategy.md) — The strategy used to parse a string into a date.
