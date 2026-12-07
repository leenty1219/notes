---
title: "AttributeScopes.FoundationAttributes.NumberFormatAttributes"
path: /documentation/foundation/attributescopes/foundationattributes/numberformatattributes
url: https://developer.apple.com/documentation/foundation/attributescopes/foundationattributes/numberformatattributes
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeScopes.FoundationAttributes.NumberFormatAttributes

*Structure*

A type for using a number format as an attribute.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct NumberFormatAttributes
```

## Topics

### Instance Properties

- [`numberPart`](numberformatattributes/numberpart.md)
- [`numberSymbol`](numberformatattributes/numbersymbol.md)

### Enumerations

- [`AttributeScopes.FoundationAttributes.NumberFormatAttributes.NumberPartAttribute`](numberformatattributes/numberpartattribute.md)
- [`AttributeScopes.FoundationAttributes.NumberFormatAttributes.SymbolAttribute`](numberformatattributes/symbolattribute.md)

## Relationships

### Conforms To

- [`AttributeScope`](../../attributescope.md) — A type that organizes attributes into a grouping, and supports dynamic member lookup and serialization of attribute keys.
- [`DecodingConfigurationProviding`](../../decodingconfigurationproviding.md) — A protocol whose conformers provide a configuration instance to help decode types that don’t support encoding by themselves.
- [`EncodingConfigurationProviding`](../../encodingconfigurationproviding.md) — A protocol whose conformers provide a configuration instance to help encode types that don’t support encoding by themselves.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using number formatting attributes

- [`numberFormat`](numberformat.md) — A property for accessing a number format attribute.
