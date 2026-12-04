---
title: "makeNotification(_:)"
path: /documentation/foundation/notificationcenter/asyncmessage/makenotification(_:)
url: https://developer.apple.com/documentation/foundation/notificationcenter/asyncmessage/makenotification(_:)
kind: method
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# makeNotification(_:)

*Type Method*

Converts a posted asynchronous message into a notification for any observers.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static func makeNotification(_ message: Self) -> Notification
```

## Parameters

- `message`: The posted `AsyncMessage`.

## Return Value

The converted [`Notification`](../../notification.md).

## Discussion

To implement this method in your own `AsyncMessage` conformance, use the properties defined by the message to populate the [`Notification`](../../notification.md)’s [`userInfo`](../../notification/userinfo.md).

## Default Implementations

### NotificationCenter.AsyncMessage Implementations

- [`makeNotification(_:)`](makenotification(__)-3760t~7af9bc.md) — Converts a posted asynchronous message into a notification for any observers.

## See Also

### Converting between messages and notifications

- [`makeMessage(_:)`](makemessage(__)~1698cc.md) — Converts a posted notification into this asynchronous message type for any observers.
