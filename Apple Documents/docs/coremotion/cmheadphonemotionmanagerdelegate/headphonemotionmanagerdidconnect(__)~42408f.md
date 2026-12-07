---
title: "headphoneMotionManagerDidConnect(_:)"
path: /documentation/coremotion/cmheadphonemotionmanagerdelegate/headphonemotionmanagerdidconnect(_:)
url: https://developer.apple.com/documentation/coremotion/cmheadphonemotionmanagerdelegate/headphonemotionmanagerdidconnect(_:)
kind: method
module: Core Motion
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 14.0+, watchOS 7.0+"
---

# headphoneMotionManagerDidConnect(_:)

*Instance Method*

Performs a callback to the delegate after you connect headphones.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 14.0+, watchOS 7.0+

```swift
optional func headphoneMotionManagerDidConnect(_ manager: CMHeadphoneMotionManager)
```

## Parameters

- `manager`: The manager for the connected headphones.

## See Also

### Connecting and Disconnecting Headphones

- [`headphoneMotionManagerDidDisconnect(_:)`](headphonemotionmanagerdiddisconnect(__)~9edd3f.md) — Performs a callback to the delegate after you disconnect headphones.
- [`CMHeadphoneMotionManager.DeviceMotionHandler`](../cmheadphonemotionmanager/devicemotionhandler.md) — The type of block callback for handling headphone-motion data.
