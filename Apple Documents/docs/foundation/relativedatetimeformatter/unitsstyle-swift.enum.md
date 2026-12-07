---
title: "RelativeDateTimeFormatter.UnitsStyle"
path: /documentation/foundation/relativedatetimeformatter/unitsstyle-swift.enum
url: https://developer.apple.com/documentation/foundation/relativedatetimeformatter/unitsstyle-swift.enum
kind: enum
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# RelativeDateTimeFormatter.UnitsStyle

*Enumeration*

A type that represents the style to use when formatting the units of relative dates.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum UnitsStyle
```

## Topics

### Formatting Date and Time Units

- [`RelativeDateTimeFormatter.UnitsStyle.abbreviated`](unitsstyle-swift.enum/abbreviated.md) — A style that uses abbreviated units, such as “2 mo. ago”.
- [`RelativeDateTimeFormatter.UnitsStyle.full`](unitsstyle-swift.enum/full.md) — A style that uses full units, such as “2 months ago”.
- [`RelativeDateTimeFormatter.UnitsStyle.short`](unitsstyle-swift.enum/short.md) — A style that uses shortened units, such as “2 mo. ago”.
- [`RelativeDateTimeFormatter.UnitsStyle.spellOut`](unitsstyle-swift.enum/spellout.md) — A style that spells out units such as “two months ago”.

### Initializers

- [`init(rawValue:)`](unitsstyle-swift.enum/init(rawvalue_)~856649.md)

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
- [`RelativeDateTimeFormatter.DateTimeStyle`](datetimestyle-swift.enum.md) — A type that represents the style to use when formatting relative dates, such as “1 week ago” or “last week”.
- [`unitsStyle`](unitsstyle-swift.property.md) — The style to use when formatting the quantity or the name of the unit, such as “1 day ago” or “one day ago”.
- [`formattingContext`](formattingcontext.md) — A description of where the formatted string will appear, allowing the formatter to capitalize the output appropriately.
