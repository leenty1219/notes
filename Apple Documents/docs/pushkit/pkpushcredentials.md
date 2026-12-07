---
title: "PKPushCredentials"
path: /documentation/pushkit/pkpushcredentials
url: https://developer.apple.com/documentation/pushkit/pkpushcredentials
kind: class
module: PushKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+"
---

# PKPushCredentials

*Class*

An object that encapsulates the device token you use to deliver push notifications to your app.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.15+, visionOS 1.0+, watchOS 6.0+

```swift
class PKPushCredentials
```

## Mentioned in

- [Supporting PushKit Notifications in Your App](supporting-pushkit-notifications-in-your-app.md)

## Overview

When registering your app’s push types, PushKit creates a `PKPushCredentials` object for each type your app supports and delivers it to your delegate’s [`pushRegistry(_:didUpdate:for:)`](pkpushregistrydelegate/pushregistry(__didupdate_for_)~305a94.md) method. Don’t create `PKPushCredentials` objects yourself.

## Topics

### Getting the Token

- [`token`](pkpushcredentials/token.md) — A unique device token to use when sending push notifications to the current device.
- [`type`](pkpushcredentials/type.md) — The push type constant associated with the token.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Registration

- [Supporting PushKit Notifications in Your App](supporting-pushkit-notifications-in-your-app.md) — Declare the types of PushKit notifications your app supports and configure objects to respond to them.
- [`PKPushRegistry`](pkpushregistry.md) — An object that requests the delivery and handles the receipt of PushKit notifications.
- [`PKPushRegistryDelegate`](pkpushregistrydelegate.md) — The methods that you use to handle incoming PushKit notifications and registration events.
