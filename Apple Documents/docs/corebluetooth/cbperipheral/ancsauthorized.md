---
title: "ancsAuthorized"
path: /documentation/corebluetooth/cbperipheral/ancsauthorized
url: https://developer.apple.com/documentation/corebluetooth/cbperipheral/ancsauthorized
kind: property
module: Core Bluetooth
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ancsAuthorized

*Instance Property*

A Boolean value that indicates if the remote device has authorization to receive data over ANCS protocol.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var ancsAuthorized: Bool { get }
```

## Discussion

If this value is [`false`](../../swift/false.md), a user authorization sets this value to [`true`](../../swift/true.md), which results in a call to the delegate’s [`centralManager(_:didUpdateANCSAuthorizationFor:)`](../cbcentralmanagerdelegate/centralmanager(__didupdateancsauthorizationfor_)~a6096a.md) method.
