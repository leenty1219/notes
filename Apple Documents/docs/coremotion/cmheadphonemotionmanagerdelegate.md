---
title: "CMHeadphoneMotionManagerDelegate"
path: /documentation/coremotion/cmheadphonemotionmanagerdelegate
url: https://developer.apple.com/documentation/coremotion/cmheadphonemotionmanagerdelegate
kind: protocol
module: Core Motion
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 14.0+, watchOS 7.0+"
---

# CMHeadphoneMotionManagerDelegate

*Protocol*

A set of methods that defines an interface for connecting and disconnecting headphones.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 14.0+, watchOS 7.0+

```swift
protocol CMHeadphoneMotionManagerDelegate : NSObjectProtocol
```

## Topics

### Connecting and Disconnecting Headphones

- [`headphoneMotionManagerDidConnect(_:)`](cmheadphonemotionmanagerdelegate/headphonemotionmanagerdidconnect(__)~42408f.md) — Performs a callback to the delegate after you connect headphones.
- [`headphoneMotionManagerDidDisconnect(_:)`](cmheadphonemotionmanagerdelegate/headphonemotionmanagerdiddisconnect(__)~9edd3f.md) — Performs a callback to the delegate after you disconnect headphones.
- [`CMHeadphoneMotionManager.DeviceMotionHandler`](cmheadphonemotionmanager/devicemotionhandler.md) — The type of block callback for handling headphone-motion data.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Getting the Delegate

- [`delegate`](cmheadphonemotionmanager/delegate.md) — The object that receives headphone motion manager events.
