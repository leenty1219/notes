---
title: "Date.ComponentsFormatStyle"
path: /documentation/foundation/date/componentsformatstyle
url: https://developer.apple.com/documentation/foundation/date/componentsformatstyle
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# Date.ComponentsFormatStyle

*Structure*

A style for formatting a date interval in terms of specific date components.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct ComponentsFormatStyle
```

## Topics

### Structures

- [`Date.ComponentsFormatStyle.Field`](componentsformatstyle/field.md)
- [`Date.ComponentsFormatStyle.Style`](componentsformatstyle/style-swift.struct.md)

### Initializers

- [`init(style:locale:calendar:fields:)`](componentsformatstyle/init(style_locale_calendar_fields_)~5cc818.md) — Shows the date interval with the specified style and the specified date and time fields.

### Instance Properties

- [`calendar`](componentsformatstyle/calendar.md)
- [`fields`](componentsformatstyle/fields.md)
- [`isPositive`](componentsformatstyle/ispositive.md) — Controls whether the format input is formatted as a positive or negative range.
- [`locale`](componentsformatstyle/locale.md)
- [`style`](componentsformatstyle/style-swift.property.md)

### Instance Methods

- [`calendar(_:)`](componentsformatstyle/calendar(__)~c7fadb.md)

### Default Implementations

- [DiscreteFormatStyle Implementations](componentsformatstyle/discreteformatstyle-implementations.md)

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`DiscreteFormatStyle`](../discreteformatstyle.md) — A format style that transforms a continuous input into a discrete output and provides information about its discretization boundaries.
- [`Encodable`](../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`FormatStyle`](../formatstyle.md) — A type that converts a given data type into a representation in another type, such as a string.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Applying date and time styles

- [`dateTime`](../formatstyle/datetime.md) — A style for formatting a date and time.
- [`Date.FormatStyle`](formatstyle.md) — A structure that creates a locale-appropriate string representation of a date instance and converts strings of dates and times into date instances.
- [`Date.ISO8601FormatStyle`](iso8601formatstyle.md) — A type that converts between dates and their ISO-8601 string representations.
- [`verbatim(_:locale:timeZone:calendar:)`](../formatstyle/verbatim(__locale_timezone_calendar_)~a8d885.md) — Returns a style for formatting a date with an explicitly-specified style.
- [`Date.VerbatimFormatStyle`](verbatimformatstyle.md) — A style that formats a date with an explicitly-specified style.
- [`interval`](../formatstyle/interval.md) — A style for formatting a date interval.
- [`Date.IntervalFormatStyle`](intervalformatstyle.md) — A format style that creates string representations of date intervals.
- [`relative(presentation:unitsStyle:)`](../formatstyle/relative(presentation_unitsstyle_)~c94a3c.md) — Returns a style for formatting a date as relative to the current date.
- [`Date.RelativeFormatStyle`](relativeformatstyle.md) — A format style that forms locale-aware string representations of a relative date or time.
- [`components(style:fields:)`](../formatstyle/components(style_fields_)~a12aba.md) — Returns a style for formatting a date interval in terms of specific date components.
