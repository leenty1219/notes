---
title: "powerStateDidChange"
path: /documentation/foundation/notificationcenter/messageidentifier/powerstatedidchange
url: https://developer.apple.com/documentation/foundation/notificationcenter/messageidentifier/powerstatedidchange
kind: property
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# powerStateDidChange

*Type Property*

An identifier for a message about a power state change.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static var powerStateDidChange: NotificationCenter.BaseMessageIdentifier<ProcessInfo.PowerStateDidChangeMessage> { get }
```

## Discussion

Use this identifier with [`NotificationCenter`](../../notificationcenter.md)’s `addObserver(of:for:using:)` or `messages(of:for:bufferSize:)` methods to observe messages of type [`ProcessInfo.PowerStateDidChangeMessage`](../../processinfo/powerstatedidchangemessage.md).

## See Also

### Identifying process info messages

- [`thermalStateDidChange`](thermalstatedidchange.md) — An identifier for a message about a thermal state change.
- [`didTerminate`](didterminate.md) — An identifier for a message about a stopped task.
