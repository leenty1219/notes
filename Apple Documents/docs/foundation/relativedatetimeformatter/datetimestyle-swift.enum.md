---
title: "RelativeDateTimeFormatter.DateTimeStyle"
path: /documentation/foundation/relativedatetimeformatter/datetimestyle-swift.enum
url: https://developer.apple.com/documentation/foundation/relativedatetimeformatter/datetimestyle-swift.enum
kind: enum
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# RelativeDateTimeFormatter.DateTimeStyle

*Enumeration*

A type that represents the style to use when formatting relative dates, such as “1 week ago” or “last week”.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum DateTimeStyle
```

## Topics

### Formatting Dates and Times

- [`RelativeDateTimeFormatter.DateTimeStyle.named`](datetimestyle-swift.enum/named.md) — A style that uses named styles to describe relative dates, such as “yesterday”, “last week”, or “next week”.
- [`RelativeDateTimeFormatter.DateTimeStyle.numeric`](datetimestyle-swift.enum/numeric.md) — A style that uses a numeric style to describe relative dates, such as “1 day ago” or “in 3 weeks”.

### Initializers

- [`init(rawValue:)`](datetimestyle-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring Formatter Options

- [`calendar`](calendar.md) — The calendar to use for formatting values that don’t have an inherent calendar of their own.
- [`locale`](locale.md) — The locale to use when formatting the date.
- [`dateTimeStyle`](datetimestyle-swift.property.md) — The style to use when describing a relative date, for example “yesterday” or “1 day ago”.
- [`unitsStyle`](unitsstyle-swift.property.md) — The style to use when formatting the quantity or the name of the unit, such as “1 day ago” or “one day ago”.
- [`RelativeDateTimeFormatter.UnitsStyle`](unitsstyle-swift.enum.md) — A type that represents the style to use when formatting the units of relative dates.
- [`formattingContext`](formattingcontext.md) — A description of where the formatted string will appear, allowing the formatter to capitalize the output appropriately.
