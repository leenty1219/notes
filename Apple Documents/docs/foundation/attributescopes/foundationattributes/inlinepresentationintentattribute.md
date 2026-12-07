---
title: "AttributeScopes.FoundationAttributes.InlinePresentationIntentAttribute"
path: /documentation/foundation/attributescopes/foundationattributes/inlinepresentationintentattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/foundationattributes/inlinepresentationintentattribute
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeScopes.FoundationAttributes.InlinePresentationIntentAttribute

*Enumeration*

A type for using an inline presentation intent as an attribute.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen enum InlinePresentationIntentAttribute
```

## Overview

An inline presentation intent applies to a run of characters inside a larger block, and covers traits like emphasis, strikethrough, and code voice.

## Relationships

### Conforms To

- [`AttributedStringKey`](../../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DecodableAttributedStringKey`](../../decodableattributedstringkey.md) — A protocol that defines how an attribute key decodes its value.
- [`EncodableAttributedStringKey`](../../encodableattributedstringkey.md) — A protocol that defines how an attribute key encodes its value.
- [`ObjectiveCConvertibleAttributedStringKey`](../../objectivecconvertibleattributedstringkey.md) — A protocol that defines Objective-C interoperability with an attribute key’s value type.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using presentation intent attributes

- [`inlinePresentationIntent`](inlinepresentationintent.md) — A property for accessing an inline presentation intent attribute.
- [`InlinePresentationIntent`](../../inlinepresentationintent.md) — A type that defines presentation intent for runs of characters for traits like emphasis, strikethrough, and code voice.
- [`presentationIntent`](presentationintent.md) — A property for accessing a presentation intent attribute.
- [`AttributeScopes.FoundationAttributes.PresentationIntentAttribute`](presentationintentattribute.md) — A type for using a presentation intent as an attribute.
- [`PresentationIntent`](../../presentationintent.md) — A type that defines presentation intent for blocks of characters like paragraphs, lists, block quotes, and tables.
