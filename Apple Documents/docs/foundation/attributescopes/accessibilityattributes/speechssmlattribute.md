---
title: "AttributeScopes.AccessibilityAttributes.SpeechSSMLAttribute"
path: /documentation/foundation/attributescopes/accessibilityattributes/speechssmlattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/accessibilityattributes/speechssmlattribute
kind: enum
module: Foundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AttributeScopes.AccessibilityAttributes.SpeechSSMLAttribute

*Enumeration*

An attribute for an SSML fragment describing how the annotated range should be spoken.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
@frozen enum SpeechSSMLAttribute
```

## Overview

The value is an SSML fragment string. Assistive technologies that produce speech use the fragment to determine pronunciation, language, pacing, and emphasis for the annotated range. Non-speech clients (e.g. Braille) ignore this attribute.

When present, this attribute takes precedence over the older single-purpose speech attributes (IPA notation, spell out, pitch, punctuation, language).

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
