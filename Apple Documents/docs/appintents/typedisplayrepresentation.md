---
title: "TypeDisplayRepresentation"
path: /documentation/appintents/typedisplayrepresentation
url: https://developer.apple.com/documentation/appintents/typedisplayrepresentation
kind: struct
module: App Intents
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+"
---

# TypeDisplayRepresentation

*Structure*

A type that describes the user interface presentation of a custom type.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS, watchOS 9.0+

```swift
struct TypeDisplayRepresentation
```

## Mentioned in

- [Defining app entities for your custom data types](defining-app-entities-for-your-custom-data-types.md)

## Topics

### Initializers

- [`init(name:numericFormat:)`](typedisplayrepresentation/init(name_numericformat_)~8fb716.md)
- [`init(name:numericFormat:synonyms:)`](typedisplayrepresentation/init(name_numericformat_synonyms_)~9b0d53.md)

### Instance Properties

- [`name`](typedisplayrepresentation/name.md) — The singular type name, e.g. “Book”.
- [`numericFormat`](typedisplayrepresentation/numericformat.md) — A string representing a count for the type, e.g. “2 books”.
- [`synonyms`](typedisplayrepresentation/synonyms.md) — A list of localized phrases that are synonyms of this particular type display representation

## Relationships

### Conforms To

- [`ExpressibleByExtendedGraphemeClusterLiteral`](../swift/expressiblebyextendedgraphemeclusterliteral.md) — A type that can be initialized with a string literal containing a single extended grapheme cluster.
- [`ExpressibleByStringLiteral`](../swift/expressiblebystringliteral.md) — A type that can be initialized with a string literal.
- [`ExpressibleByUnicodeScalarLiteral`](../swift/expressiblebyunicodescalarliteral.md) — A type that can be initialized with a string literal containing a single Unicode scalar value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data representations

- [`DisplayRepresentation`](displayrepresentation.md) — A type that describes the user interface presentation of a custom type.
- [`DisplayRepresentable`](displayrepresentable.md) — An interface for providing a dynamic visual representation of a specific type and instances of that type.
- [`InstanceDisplayRepresentable`](instancedisplayrepresentable.md) — An interface for providing the visual representation for an instance of a specific type.
- [`TypeDisplayRepresentable`](typedisplayrepresentable.md) — An interface for providing the visual representation of a specific type.
- [`StaticDisplayRepresentable`](staticdisplayrepresentable.md) — An interface for providing a static visual representation of a specific type.
- [`CaseDisplayRepresentable`](casedisplayrepresentable.md) — An interface for providing the visual representation for an iterable collection of values.
