---
title: "AttributeScopes.TranslationAttributes"
path: /documentation/foundation/attributescopes/translationattributes
url: https://developer.apple.com/documentation/foundation/attributescopes/translationattributes
kind: struct
module: Foundation
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AttributeScopes.TranslationAttributes

*Structure*

A scope that defines translation-specific properties on attributed strings.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct TranslationAttributes
```

## Overview

Use this scope to access translation attributes when working with [`AttributedString`](../attributedstring.md) instances.

## Topics

### Handling translation behavior

- [`skipsTranslation`](translationattributes/skipstranslation.md) — An attribute that marks portions of an attributed string to be excluded from translation.
- [`AttributeScopes.TranslationAttributes.SkipTranslationAttribute`](translationattributes/skiptranslationattribute.md) — The attribute key for skipping translation.

## Relationships

### Conforms To

- [`AttributeScope`](../attributescope.md) — A type that organizes attributes into a grouping, and supports dynamic member lookup and serialization of attribute keys.
- [`DecodingConfigurationProviding`](../decodingconfigurationproviding.md) — A protocol whose conformers provide a configuration instance to help decode types that don’t support encoding by themselves.
- [`EncodingConfigurationProviding`](../encodingconfigurationproviding.md) — A protocol whose conformers provide a configuration instance to help encode types that don’t support encoding by themselves.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Translation-Defined Attributes

- [`translation`](translation.md) — Provides access to translation-related attributes.
