---
title: "AttributeScopes.TranslationAttributes.SkipTranslationAttribute"
path: /documentation/foundation/attributescopes/translationattributes/skiptranslationattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/translationattributes/skiptranslationattribute
kind: enum
module: Foundation
platforms: "iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AttributeScopes.TranslationAttributes.SkipTranslationAttribute

*Enumeration*

The attribute key for skipping translation.

**Availability:** iOS 26.4+, iPadOS 26.4+, Mac Catalyst 26.4+, macOS 26.4+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@frozen enum SkipTranslationAttribute
```

## Topics

### Using attrubute properties

- [`AttributeScopes.TranslationAttributes.SkipTranslationAttribute.Value`](skiptranslationattribute/value.md) — A type that stores whether to exclude the associated text range from translation.
- [`name`](skiptranslationattribute/name.md) — The identifier of the attribute for serialization and identification.

## Relationships

### Conforms To

- [`AttributedStringKey`](../../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Handling translation behavior

- [`skipsTranslation`](skipstranslation.md) — An attribute that marks portions of an attributed string to be excluded from translation.
