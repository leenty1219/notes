---
title: "AttributeScopes.AccessibilityAttributes.AnnouncementPriorityAttribute"
path: /documentation/foundation/attributescopes/accessibilityattributes/announcementpriorityattribute
url: https://developer.apple.com/documentation/foundation/attributescopes/accessibilityattributes/announcementpriorityattribute
kind: enum
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# AttributeScopes.AccessibilityAttributes.AnnouncementPriorityAttribute

*Enumeration*

An attribute to define the urgency of the announcement.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
@frozen enum AnnouncementPriorityAttribute
```

## Overview

For example, when `low` is specified, announcements are queued and spoken when other speech utterances have completed. When `default` is specified, announcements will interrupt existing speech, but are interruptible if a new speech utterance is started. When `high` is specified, announcements will interrupt other speech and cannot be interrupted once started.

## Topics

### Enumerations

- [`AttributeScopes.AccessibilityAttributes.AnnouncementPriorityAttribute.AnnouncementPriority`](announcementpriorityattribute/announcementpriority.md) — A priority level used by accessibility clients, such as VoiceOver, to control how announcements are queued and presented.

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
