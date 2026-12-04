---
title: "Date.AnchoredRelativeFormatStyle"
path: /documentation/foundation/date/anchoredrelativeformatstyle
url: https://developer.apple.com/documentation/foundation/date/anchoredrelativeformatstyle
kind: struct
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# Date.AnchoredRelativeFormatStyle

*Structure*

A relative format style that is detached from the system time, and instead formats an anchor date relative to the format input.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
struct AnchoredRelativeFormatStyle
```

## Topics

### Initializers

- [`init(anchor:allowedFields:presentation:unitsStyle:locale:calendar:capitalizationContext:)`](anchoredrelativeformatstyle/init(anchor_allowedfields_presentation_unitsstyle_locale_calendar_capitalizationcontext_)~fde9ce.md) — Create a relative format style that is detached from the system time, and instead formats an anchor date relative to the format input.
- [`init(anchor:presentation:unitsStyle:locale:calendar:capitalizationContext:)`](anchoredrelativeformatstyle/init(anchor_presentation_unitsstyle_locale_calendar_capitalizationcontext_)~acc589.md) — Create a relative format style that is detached from the system time, and instead formats an anchor date relative to the format input.

### Instance Properties

- [`allowedFields`](anchoredrelativeformatstyle/allowedfields.md) — The fields that can be used in the formatted output.
- [`anchor`](anchoredrelativeformatstyle/anchor.md) — The date the formatted output refers to from the perspective of the input values.
- [`calendar`](anchoredrelativeformatstyle/calendar.md)
- [`capitalizationContext`](anchoredrelativeformatstyle/capitalizationcontext.md)
- [`locale`](anchoredrelativeformatstyle/locale.md)
- [`presentation`](anchoredrelativeformatstyle/presentation-swift.property.md)
- [`unitsStyle`](anchoredrelativeformatstyle/unitsstyle-swift.property.md)

### Type Aliases

- [`Date.AnchoredRelativeFormatStyle.Field`](anchoredrelativeformatstyle/field.md)
- [`Date.AnchoredRelativeFormatStyle.Presentation`](anchoredrelativeformatstyle/presentation-swift.typealias.md)
- [`Date.AnchoredRelativeFormatStyle.UnitsStyle`](anchoredrelativeformatstyle/unitsstyle-swift.typealias.md)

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
