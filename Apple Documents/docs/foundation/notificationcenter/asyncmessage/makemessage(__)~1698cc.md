---
title: "makeMessage(_:)"
path: /documentation/foundation/notificationcenter/asyncmessage/makemessage(_:)
url: https://developer.apple.com/documentation/foundation/notificationcenter/asyncmessage/makemessage(_:)
kind: method
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# makeMessage(_:)

*Type Method*

Converts a posted notification into this asynchronous message type for any observers.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
static func makeMessage(_ notification: Notification) -> Self?
```

## Parameters

- `notification`: The posted [`Notification`](../../notification.md).

## Return Value

The converted `AsyncMessage`, or `nil` if conversion is not possible.

## Discussion

To implement this method in your own `AsyncMessage` conformance, retrieve values from the [`Notification`](../../notification.md)’s [`userInfo`](../../notification/userinfo.md) and set them as properties on the message.

## Default Implementations

### NotificationCenter.AsyncMessage Implementations

- [`makeMessage(_:)`](makemessage(__)-2l2y5~0e5645.md) — Converts a posted notification into this asynchronous message type for any observers.

## See Also

### Converting between messages and notifications

- [`makeNotification(_:)`](makenotification(__)~0026c6.md) — Converts a posted asynchronous message into a notification for any observers.
