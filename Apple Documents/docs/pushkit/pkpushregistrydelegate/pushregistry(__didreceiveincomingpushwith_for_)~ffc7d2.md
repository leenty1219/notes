---
title: "pushRegistry(_:didReceiveIncomingPushWith:for:)"
path: /documentation/pushkit/pkpushregistrydelegate/pushregistry(_:didreceiveincomingpushwith:for:)
url: https://developer.apple.com/documentation/pushkit/pkpushregistrydelegate/pushregistry(_:didreceiveincomingpushwith:for:)
kind: method
module: PushKit
platforms: "iOS 8.0+ (deprecated 11.0), iPadOS 8.0+ (deprecated 11.0), Mac Catalyst 8.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0)"
---

# pushRegistry(_:didReceiveIncomingPushWith:for:)

*Instance Method*

Notifies the delegate that a remote push has been received.

**Availability:** iOS 8.0+ (deprecated 11.0), iPadOS 8.0+ (deprecated 11.0), Mac Catalyst 8.0+ (deprecated 11.0), visionOS 1.0+ (deprecated 1.0)

```swift
optional func pushRegistry(_ registry: PKPushRegistry, didReceiveIncomingPushWith payload: PKPushPayload, for type: PKPushType)
```

## Parameters

- `registry`: The [`PKPushRegistry`](../pkpushregistry.md) instance responsible for the delegate callback.
- `payload`: The push payload sent by a developer via APNS server API.
- `type`: This is a [`PKPushType`](../pkpushtype.md) constant, which is present in `[registry desiredPushTypes]`.

## Discussion

This method is invoked when a push notification has been received for the specified push type.
