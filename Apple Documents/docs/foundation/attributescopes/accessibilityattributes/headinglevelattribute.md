---
title: "AttributeScopes.AccessibilityAttributes.HeadingLevelAttribute"
path: /documentation/foundation/attributescopes/accessibilityattributes/headinglevelattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/accessibilityattributes/headinglevelattribute
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeScopes.AccessibilityAttributes.HeadingLevelAttribute

*Enumeration*

An attribute for the level of this heading.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen enum HeadingLevelAttribute
```

## Overview

Assistive technologies can use this property to improve navigation and describe the level number of levels [`AttributeScopes.AccessibilityAttributes.HeadingLevelAttribute.HeadingLevel.h1`](headinglevelattribute/headinglevel/h1.md) through [`AttributeScopes.AccessibilityAttributes.HeadingLevelAttribute.HeadingLevel.h6`](headinglevelattribute/headinglevel/h6.md) alongside the text.

For example, you can rank sections within UI using a heading level. The most important section is marked with[`AttributeScopes.AccessibilityAttributes.HeadingLevelAttribute.HeadingLevel.h1`](headinglevelattribute/headinglevel/h1.md). Nested sections can use subsequent heading levels. For unranked headings, use [`AttributeScopes.AccessibilityAttributes.HeadingLevelAttribute.HeadingLevel.unspecified`](headinglevelattribute/headinglevel/unspecified.md).

## Topics

### Enumerations

- [`AttributeScopes.AccessibilityAttributes.HeadingLevelAttribute.HeadingLevel`](headinglevelattribute/headinglevel.md) — The hierarchy of a heading in relation other headings.

## Relationships

### Conforms To

- [`AttributedStringKey`](../../attributedstringkey.md) — A type that defines an attribute’s name and type.
- [`BitwiseCopyable`](../../../swift/bitwisecopyable.md)
- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DecodableAttributedStringKey`](../../decodableattributedstringkey.md) — A protocol that defines how an attribute key decodes its value.
- [`EncodableAttributedStringKey`](../../encodableattributedstringkey.md) — A protocol that defines how an attribute key encodes its value.
- [`MarkdownDecodableAttributedStringKey`](../../markdowndecodableattributedstringkey.md) — A protocol that defines how an attribute key decodes a value that corresponds to Markdown syntax.
- [`ObjectiveCConvertibleAttributedStringKey`](../../objectivecconvertibleattributedstringkey.md) — A protocol that defines Objective-C interoperability with an attribute key’s value type.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
