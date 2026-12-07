---
title: "didChange"
path: /documentation/foundation/notificationcenter/messageidentifier/didchange-187tw
url: https://developer.apple.com/documentation/foundation/notificationcenter/messageidentifier/didchange-187tw
kind: property
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# didChange

*Type Property*

An identifier for a message about a change in a user defaults setting.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static var didChange: NotificationCenter.BaseMessageIdentifier<UserDefaults.DidChangeMessage> { get }
```

## Discussion

Use this identifier with [`NotificationCenter`](../../notificationcenter.md)’s `addObserver(of:for:using:)` or `messages(of:for:bufferSize:)` methods to observe messages of type [`UserDefaults.DidChangeMessage`](../../userdefaults/didchangemessage.md).

## See Also

### Identifying defaults messages

- [`sizeLimitExceeded`](sizelimitexceeded.md) — An identifier for a message about a user defaults database exceeding its maximum size.
