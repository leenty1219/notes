---
title: "AttributeScopes.AccessibilityAttributes.AnnouncementPriorityAttribute.AnnouncementPriority"
path: /documentation/foundation/attributescopes/accessibilityattributes/announcementpriorityattribute/announcementpriority
url: https://developer.apple.com/documentation/foundation/attributescopes/accessibilityattributes/announcementpriorityattribute/announcementpriority
kind: enum
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# AttributeScopes.AccessibilityAttributes.AnnouncementPriorityAttribute.AnnouncementPriority

*Enumeration*

A priority level used by accessibility clients, such as VoiceOver, to control how announcements are queued and presented.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
enum AnnouncementPriority
```

## Topics

### Enumeration Cases

- [`AttributeScopes.AccessibilityAttributes.AnnouncementPriorityAttribute.AnnouncementPriority.default`](announcementpriority/default.md) — Announcements will interrupt existing speech, but are interruptible if a new speech utterance is started.
- [`AttributeScopes.AccessibilityAttributes.AnnouncementPriorityAttribute.AnnouncementPriority.high`](announcementpriority/high.md) — Announcements will interrupt other speech and cannot be interrupted once started.
- [`AttributeScopes.AccessibilityAttributes.AnnouncementPriorityAttribute.AnnouncementPriority.low`](announcementpriority/low.md) — Announcements are queued and spoken when other speech utterances have completed.

## Relationships

### Conforms To

- [`Copyable`](../../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
