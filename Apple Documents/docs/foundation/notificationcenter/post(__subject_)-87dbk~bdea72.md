---
title: "post(_:subject:)"
path: /documentation/foundation/notificationcenter/post(_:subject:)-87dbk
url: https://developer.apple.com/documentation/foundation/notificationcenter/post(_:subject:)-87dbk
kind: method
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# post(_:subject:)

*Instance Method*

Posts a given main actor message to the notification center.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@MainActor func post<Message>(_ message: Message, subject: Message.Subject) where Message : NotificationCenter.MainActorMessage, Message.Subject : AnyObject
```

## Parameters

- `message`: The message to post.
- `subject`: The subject instance that corresponds to the message.

## See Also

### Posting notification messages

- [`post(_:)`](post(__)-19s7b~5b1d1a.md) — Posts a given main actor message to the notification center.
- [`post(_:subject:)`](post(__subject_)-5271w~f40d49.md) — Posts a given asynchronous message to the notification center.
- [`post(_:)`](post(__)-7ia4j~b2b448.md) — Posts a given asynchronous message to the notification center.
