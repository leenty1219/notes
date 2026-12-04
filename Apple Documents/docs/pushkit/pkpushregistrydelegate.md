---
title: "PKPushRegistryDelegate"
path: /documentation/pushkit/pkpushregistrydelegate
url: https://developer.apple.com/documentation/pushkit/pkpushregistrydelegate
kind: protocol
module: PushKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# PKPushRegistryDelegate

*Protocol*

The methods that you use to handle incoming PushKit notifications and registration events.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
protocol PKPushRegistryDelegate : NSObjectProtocol
```

## Overview

Implement the methods of this protocol in an object of your app and assign that object to the [`delegate`](pkpushregistry/delegate.md) property of your `PKPushRegistry` object. Use the methods of this protocol to process incoming notifications and to react to token registration and invalidation.

## Topics

### Responding to Registration Events

- [`pushRegistry(_:didUpdate:for:)`](pkpushregistrydelegate/pushregistry(__didupdate_for_)~305a94.md) — Tells the delegate that the system updated the credentials for the specified type of push notification.
- [`pushRegistry(_:didInvalidatePushTokenFor:)`](pkpushregistrydelegate/pushregistry(__didinvalidatepushtokenfor_)~b9b617.md) — Tells the delegate that the system invalidated the push token for the specified type.

### Handling an Incoming Notification

- [`pushRegistry(_:didReceiveIncomingPushWith:for:completion:)`](pkpushregistrydelegate/pushregistry(__didreceiveincomingpushwith_for_completion_)~67a04b.md) — Tells the delegate that a remote push notification arrived.

### Deprecated Methods

- [`pushRegistry(_:didReceiveIncomingPushWith:for:)`](pkpushregistrydelegate/pushregistry(__didreceiveincomingpushwith_for_)~ffc7d2.md) — Notifies the delegate that a remote push has been received. *(deprecated)*

### Instance Methods

- [`pushRegistry(_:didReceiveIncomingVoIPPushWith:metadata:withCompletionHandler:)`](pkpushregistrydelegate/pushregistry(__didreceiveincomingvoippushwith_metadata_withcompletionhandler_)~163c01.md) — The system calls this method when it receives a VoIP push notification. Use this method to extract data from the notification’s payload and to report a VoIP call using CallKit or LiveCommunicationKit.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Registration

- [Supporting PushKit Notifications in Your App](supporting-pushkit-notifications-in-your-app.md) — Declare the types of PushKit notifications your app supports and configure objects to respond to them.
- [`PKPushRegistry`](pkpushregistry.md) — An object that requests the delivery and handles the receipt of PushKit notifications.
- [`PKPushCredentials`](pkpushcredentials.md) — An object that encapsulates the device token you use to deliver push notifications to your app.
