---
title: "FormatStyleCapitalizationContext"
path: /documentation/foundation/formatstylecapitalizationcontext
url: https://developer.apple.com/documentation/foundation/formatstylecapitalizationcontext
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# FormatStyleCapitalizationContext

*Structure*

The capitalization formatting context used when formatting dates and times.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct FormatStyleCapitalizationContext
```

## Topics

### Customizing Style Behavior

- [`unknown`](formatstylecapitalizationcontext/unknown.md)
- [`standalone`](formatstylecapitalizationcontext/standalone.md) — For stand-alone usage, such as an isolated name on a calendar page.
- [`listItem`](formatstylecapitalizationcontext/listitem.md) — For use in a UI list or menu item.
- [`beginningOfSentence`](formatstylecapitalizationcontext/beginningofsentence.md)
- [`middleOfSentence`](formatstylecapitalizationcontext/middleofsentence.md)

## Relationships

### Conforms To

- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data formatting in Swift

- [Language Introspector](language-introspector.md) — Converts data into human-readable text using formatters and locales.
- [`FormatStyle`](formatstyle.md) — A type that converts a given data type into a representation in another type, such as a string.
- [`IntegerFormatStyle`](integerformatstyle.md) — A structure that converts between integer values and their textual representations.
- [`FloatingPointFormatStyle`](floatingpointformatstyle.md) — A structure that converts between floating-point values and their textual representations.
- [`Decimal.FormatStyle`](decimal/formatstyle.md) — A structure that converts between decimal values and their textual representations.
- [`ListFormatStyle`](listformatstyle.md) — A type that formats lists of items with a separator and conjunction appropriate for a given locale.
- [`StringStyle`](stringstyle.md)
- [`URL.FormatStyle`](url/formatstyle.md) — A structure that converts between URL instances and their textual representations.
- [Format Style Configurations](format-style-configurations.md) — Behaviors for traits like numeric precision, rounding, and scale, used for formatting and parsing numeric values.
