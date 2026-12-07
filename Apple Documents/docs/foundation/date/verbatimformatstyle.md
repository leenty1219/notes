---
title: "Date.VerbatimFormatStyle"
path: /documentation/foundation/date/verbatimformatstyle
url: https://developer.apple.com/documentation/foundation/date/verbatimformatstyle
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Date.VerbatimFormatStyle

*Structure*

A style that formats a date with an explicitly-specified style.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct VerbatimFormatStyle
```

## Topics

### Structures

- [`Date.VerbatimFormatStyle.Attributed`](verbatimformatstyle/attributed-swift.struct.md) — The type preserving attributed variant of this style.

### Initializers

- [`init(format:locale:timeZone:calendar:)`](verbatimformatstyle/init(format_locale_timezone_calendar_)~b75782.md)

### Instance Properties

- [`attributed`](verbatimformatstyle/attributed-swift.property.md) — Returns a type erased attributed variant of this style. *(deprecated)*
- [`attributedStyle`](verbatimformatstyle/attributedstyle.md) — Return the type preserving attributed variant of this style.
- [`calendar`](verbatimformatstyle/calendar.md)
- [`locale`](verbatimformatstyle/locale.md) — Use system locale if nil or unspecified.
- [`timeZone`](verbatimformatstyle/timezone.md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomConsumingRegexComponent`](../../swift/customconsumingregexcomponent.md)
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`DiscreteFormatStyle`](../discreteformatstyle.md) — A format style that transforms a continuous input into a discrete output and provides information about its discretization boundaries.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`FormatStyle`](../formatstyle.md) — A type that converts a given data type into a representation in another type, such as a string.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`ParseableFormatStyle`](../parseableformatstyle.md) — A type that can convert a given input data type into a representation in an output type.
- [`RegexComponent`](../../swift/regexcomponent.md) — A type that represents a regular expression.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Applying date and time styles

- [`dateTime`](../formatstyle/datetime.md) — A style for formatting a date and time.
- [`Date.FormatStyle`](formatstyle.md) — A structure that creates a locale-appropriate string representation of a date instance and converts strings of dates and times into date instances.
- [`Date.ISO8601FormatStyle`](iso8601formatstyle.md) — A type that converts between dates and their ISO-8601 string representations.
- [`verbatim(_:locale:timeZone:calendar:)`](../formatstyle/verbatim(__locale_timezone_calendar_)~a8d885.md) — Returns a style for formatting a date with an explicitly-specified style.
- [`interval`](../formatstyle/interval.md) — A style for formatting a date interval.
- [`Date.IntervalFormatStyle`](intervalformatstyle.md) — A format style that creates string representations of date intervals.
- [`relative(presentation:unitsStyle:)`](../formatstyle/relative(presentation_unitsstyle_)~c94a3c.md) — Returns a style for formatting a date as relative to the current date.
- [`Date.RelativeFormatStyle`](relativeformatstyle.md) — A format style that forms locale-aware string representations of a relative date or time.
- [`components(style:fields:)`](../formatstyle/components(style_fields_)~a12aba.md) — Returns a style for formatting a date interval in terms of specific date components.
- [`Date.ComponentsFormatStyle`](componentsformatstyle.md) — A style for formatting a date interval in terms of specific date components.
