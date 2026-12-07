---
title: "headphoneMotionManagerDidDisconnect(_:)"
path: /documentation/coremotion/cmheadphonemotionmanagerdelegate/headphonemotionmanagerdiddisconnect(_:)
url: https://developer.apple.com/documentation/coremotion/cmheadphonemotionmanagerdelegate/headphonemotionmanagerdiddisconnect(_:)
kind: method
module: Core Motion
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 14.0+, watchOS 7.0+"
---

# headphoneMotionManagerDidDisconnect(_:)

*Instance Method*

Performs a callback to the delegate after you disconnect headphones.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 14.0+, watchOS 7.0+

```swift
optional func headphoneMotionManagerDidDisconnect(_ manager: CMHeadphoneMotionManager)
```

## Parameters

- `manager`: The manager for the disconnected headphones.

## See Also

### Connecting and Disconnecting Headphones

- [`headphoneMotionManagerDidConnect(_:)`](headphonemotionmanagerdidconnect(__)~42408f.md) — Performs a callback to the delegate after you connect headphones.
- [`CMHeadphoneMotionManager.DeviceMotionHandler`](../cmheadphonemotionmanager/devicemotionhandler.md) — The type of block callback for handling headphone-motion data.
