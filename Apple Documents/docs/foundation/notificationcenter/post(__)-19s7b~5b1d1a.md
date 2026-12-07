---
title: "post(_:)"
path: /documentation/foundation/notificationcenter/post(_:)-19s7b
url: https://developer.apple.com/documentation/foundation/notificationcenter/post(_:)-19s7b
kind: method
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# post(_:)

*Instance Method*

Posts a given main actor message to the notification center.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@MainActor func post<Message>(_ message: Message) where Message : NotificationCenter.MainActorMessage
```

## Parameters

- `message`: The message to post.

## See Also

### Posting notification messages

- [`post(_:subject:)`](post(__subject_)-87dbk~bdea72.md) — Posts a given main actor message to the notification center.
- [`post(_:subject:)`](post(__subject_)-5271w~f40d49.md) — Posts a given asynchronous message to the notification center.
- [`post(_:)`](post(__)-7ia4j~b2b448.md) — Posts a given asynchronous message to the notification center.
