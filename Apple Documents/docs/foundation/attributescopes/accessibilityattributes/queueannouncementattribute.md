---
title: "AttributeScopes.AccessibilityAttributes.QueueAnnouncementAttribute"
path: /documentation/foundation/attributescopes/accessibilityattributes/queueannouncementattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/accessibilityattributes/queueannouncementattribute
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# AttributeScopes.AccessibilityAttributes.QueueAnnouncementAttribute

*Enumeration*

An attribute to define if speech announcements spoken by VoiceOver should be queued behind existing speech rather than interrupting speech in progress.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen enum QueueAnnouncementAttribute
```

## Overview

When `true`, the announcement will be queued behind existing speech. When `false`, it will interrupt existing speech. By default, announcements interrupt existing speech.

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
