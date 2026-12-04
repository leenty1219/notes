---
title: "NotificationCenter.BaseMessageIdentifier"
path: /documentation/foundation/notificationcenter/basemessageidentifier
url: https://developer.apple.com/documentation/foundation/notificationcenter/basemessageidentifier
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NotificationCenter.BaseMessageIdentifier

*Structure*

A type for use when defining optional Message identifiers.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct BaseMessageIdentifier<MessageType>
```

## Overview

See [`NotificationCenter.MessageIdentifier`](messageidentifier.md) for an example of how to use this type when defining your own message identifiers.

## Topics

### Creating an identifier for a main actor message

- [`init()`](basemessageidentifier/init()-66tt2.md)

### Creating an identifier for an asynchronous message

- [`init()`](basemessageidentifier/init()-2yi72.md)

## Relationships

### Conforms To

- [`NotificationCenter.MessageIdentifier`](messageidentifier.md) — An optional identifier to associate a given message with a given type.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Using message identifiers

- [`NotificationCenter.MessageIdentifier`](messageidentifier.md) — An optional identifier to associate a given message with a given type.
