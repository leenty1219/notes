---
title: "CMCustomNotificationInfo"
path: /documentation/coremedia/cmcustomnotificationinfo
url: https://developer.apple.com/documentation/coremedia/cmcustomnotificationinfo
kind: struct
module: Core Media
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# CMCustomNotificationInfo

*Structure*

Holds custom userInfo for notification sent for a buffer event.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct CMCustomNotificationInfo
```

## Topics

### Initializers

- [`init(userInfo:)`](cmcustomnotificationinfo/init(userinfo_)~3468cd.md)

### Instance Properties

- [`userInfo`](cmcustomnotificationinfo/userinfo.md)

## Relationships

### Conforms To

- [`CVAttachmentValueRepresentable`](../corevideo/cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`ExpressibleByDictionaryLiteral`](../swift/expressiblebydictionaryliteral.md) — A type that can be initialized using a dictionary literal.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
