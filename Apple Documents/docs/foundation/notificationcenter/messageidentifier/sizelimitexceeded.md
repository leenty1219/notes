---
title: "sizeLimitExceeded"
path: /documentation/foundation/notificationcenter/messageidentifier/sizelimitexceeded
url: https://developer.apple.com/documentation/foundation/notificationcenter/messageidentifier/sizelimitexceeded
kind: property
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# sizeLimitExceeded

*Type Property*

An identifier for a message about a user defaults database exceeding its maximum size.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static var sizeLimitExceeded: NotificationCenter.BaseMessageIdentifier<UserDefaults.SizeLimitExceededMessage> { get }
```

## Discussion

Use this identifier with [`NotificationCenter`](../../notificationcenter.md)’s `addObserver(of:for:using:)` or `messages(of:for:bufferSize:)` methods to observe messages of type [`UserDefaults.SizeLimitExceededMessage`](../../userdefaults/sizelimitexceededmessage.md).

## See Also

### Identifying defaults messages

- [`didChange`](didchange-187tw.md) — An identifier for a message about a change in a user defaults setting.
