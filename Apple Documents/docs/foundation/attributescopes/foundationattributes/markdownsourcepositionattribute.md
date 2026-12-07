---
title: "AttributeScopes.FoundationAttributes.MarkdownSourcePositionAttribute"
path: /documentation/foundation/attributescopes/foundationattributes/markdownsourcepositionattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/foundationattributes/markdownsourcepositionattribute
kind: enum
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# AttributeScopes.FoundationAttributes.MarkdownSourcePositionAttribute

*Enumeration*

A type for using a markdown source position as an attribute.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
@frozen enum MarkdownSourcePositionAttribute
```

## Topics

### Encoding and Decoding

- [`name`](markdownsourcepositionattribute/name.md) — The name of the attribute, for use in encoding and decoding.
- [`AttributeScopes.FoundationAttributes.MarkdownSourcePositionAttribute.Value`](markdownsourcepositionattribute/value.md) — The value type of a Markdown source position attribute.

### Supporting Types

- [`AttributedString.MarkdownSourcePosition`](../../attributedstring/markdownsourceposition.md) — The position of attributed string text in its original Markdown source string.

## Relationships

### Conforms To

- [`AttributedStringKey`](../../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DecodableAttributedStringKey`](../../decodableattributedstringkey.md) — A protocol that defines how an attribute key decodes its value.
- [`EncodableAttributedStringKey`](../../encodableattributedstringkey.md) — A protocol that defines how an attribute key encodes its value.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using Markdown source position attributes

- [`markdownSourcePosition`](markdownsourceposition.md) — A property for accessing a Markdown source position attribute.
