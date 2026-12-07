---
title: "makeNotification(_:)"
path: /documentation/foundation/notificationcenter/mainactormessage/makenotification(_:)
url: https://developer.apple.com/documentation/foundation/notificationcenter/mainactormessage/makenotification(_:)
kind: method
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# makeNotification(_:)

*Type Method*

Converts a posted main actor message into a notification for any observers.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
@MainActor static func makeNotification(_ message: Self) -> Notification
```

## Parameters

- `message`: The posted `MainActorMessage`.

## Return Value

The converted [`Notification`](../../notification.md).

## Discussion

To implement this method in your own `MainActorMessage` conformance, use the properties defined by the message to populate the [`Notification`](../../notification.md)’s [`userInfo`](../../notification/userinfo.md).

## Default Implementations

### NotificationCenter.MainActorMessage Implementations

- [`makeNotification(_:)`](makenotification(__)-4xbaj~491cb9.md) — Converts a posted main actor message into a notification for any observers.

## See Also

### Converting between messages and notifications

- [`makeMessage(_:)`](makemessage(__)~1698cc.md) — Converts a posted notification into this main actor message type for any observers.
