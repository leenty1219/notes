---
title: "pushRegistry(_:didUpdate:for:)"
path: /documentation/pushkit/pkpushregistrydelegate/pushregistry(_:didupdate:for:)
url: https://developer.apple.com/documentation/pushkit/pkpushregistrydelegate/pushregistry(_:didupdate:for:)
kind: method
module: PushKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# pushRegistry(_:didUpdate:for:)

*Instance Method*

Tells the delegate that the system updated the credentials for the specified type of push notification.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
func pushRegistry(_ registry: PKPushRegistry, didUpdate pushCredentials: PKPushCredentials, for type: PKPushType)
```

## Parameters

- `registry`: The [`PKPushRegistry`](../pkpushregistry.md) instance responsible for the delegate callback.
- `pushCredentials`: The push credentials that can be used to send pushes to the device for the specified push type.
- `type`: One of the requested notification types. This type is present in the [`desiredPushTypes`](../pkpushregistry/desiredpushtypes.md) property of the push registry.

## Mentioned in

- [Supporting PushKit Notifications in Your App](../supporting-pushkit-notifications-in-your-app.md)

## Discussion

The system calls this method when it receives new credentials (including a push token) for the specified push type.

## See Also

### Responding to Registration Events

- [`pushRegistry(_:didInvalidatePushTokenFor:)`](pushregistry(__didinvalidatepushtokenfor_)~b9b617.md) — Tells the delegate that the system invalidated the push token for the specified type.
