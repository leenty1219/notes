---
title: "didTerminate"
path: /documentation/foundation/notificationcenter/messageidentifier/didterminate
url: https://developer.apple.com/documentation/foundation/notificationcenter/messageidentifier/didterminate
kind: property
module: Foundation
platforms: "macOS 26.0+"
---

# didTerminate

*Type Property*

An identifier for a message about a stopped task.

**Availability:** macOS 26.0+

```swift
static var didTerminate: NotificationCenter.BaseMessageIdentifier<Process.DidTerminateMessage> { get }
```

## Discussion

Use this identifier with [`NotificationCenter`](../../notificationcenter.md)’s `addObserver(of:for:using:)` or `messages(of:for:bufferSize:)` methods to observe messages of type [`Process.DidTerminateMessage`](../../process/didterminatemessage.md).

## See Also

### Identifying process info messages

- [`powerStateDidChange`](powerstatedidchange.md) — An identifier for a message about a power state change.
- [`thermalStateDidChange`](thermalstatedidchange.md) — An identifier for a message about a thermal state change.
