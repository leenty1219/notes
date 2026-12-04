---
title: "makeMessage(_:)"
path: /documentation/foundation/notificationcenter/mainactormessage/makemessage(_:)
url: https://developer.apple.com/documentation/foundation/notificationcenter/mainactormessage/makemessage(_:)
kind: method
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# makeMessage(_:)

*Type Method*

Converts a posted notification into this main actor message type for any observers.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@MainActor static func makeMessage(_ notification: Notification) -> Self?
```

## Parameters

- `notification`: The posted [`Notification`](../../notification.md).

## Return Value

The converted `MainActorMessage` or `nil` if conversion is not possible.

## Discussion

To implement this method in your own `MainActorMessage` conformance, retrieve values from the [`Notification`](../../notification.md)’s [`userInfo`](../../notification/userinfo.md) and set them as properties on the message.

## Default Implementations

### NotificationCenter.MainActorMessage Implementations

- [`makeMessage(_:)`](makemessage(__)-7vlo6~0b20c0.md) — Converts a posted notification into this main actor message type for any observers.

## See Also

### Converting between messages and notifications

- [`makeNotification(_:)`](makenotification(__)~0026c6.md) — Converts a posted main actor message into a notification for any observers.
