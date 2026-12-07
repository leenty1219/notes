---
title: "AttributeScopes.AccessibilityAttributes.IPANotationAttribute"
path: /documentation/foundation/attributescopes/accessibilityattributes/ipanotationattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/accessibilityattributes/ipanotationattribute
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeScopes.AccessibilityAttributes.IPANotationAttribute

*Enumeration*

An attribute to define the International Phonetic Alphabet representation for speech.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen enum IPANotationAttribute
```

## Overview

The IPA representation defines pronunciation of words that have the same spelling but different sounds.

For example, consider the different pronunciations of the word “live” in the following two sentences:

- “Anne wants to live on Main Street.”
- “Maria wants to go to the live concert.”

In the first sentence, “live” rhymes with “give.”  Its IPA representation would be “lɪv”. In the second sentence, it rhymes with “hive”. Its IPA representation would be “laɪv”.

> **Note**
>
> This attribute is not used on macOS

## Relationships

### Conforms To

- [`AttributedStringKey`](../../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DecodableAttributedStringKey`](../../decodableattributedstringkey.md) — A protocol that defines how an attribute key decodes its value.
- [`EncodableAttributedStringKey`](../../encodableattributedstringkey.md) — A protocol that defines how an attribute key encodes its value.
- [`MarkdownDecodableAttributedStringKey`](../../markdowndecodableattributedstringkey.md) — A protocol that defines how an attribute key decodes a value that corresponds to Markdown syntax.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
