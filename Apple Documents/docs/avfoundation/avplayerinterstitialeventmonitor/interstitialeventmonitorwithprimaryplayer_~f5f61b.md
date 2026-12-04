---
title: "interstitialEventMonitorWithPrimaryPlayer:"
path: /documentation/avfoundation/avplayerinterstitialeventmonitor/interstitialeventmonitorwithprimaryplayer:
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialeventmonitor/interstitialeventmonitorwithprimaryplayer:
kind: method
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# interstitialEventMonitorWithPrimaryPlayer:

*Type Method*

A convenience initializer that creates an observer with a player item.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```occ
+ (instancetype) interstitialEventMonitorWithPrimaryPlayer:(AVPlayer *) primaryPlayer;
```

## Parameters

- `primaryPlayer`: An object that plays the primary content.

## See Also

### Creating a monitor

- [`init(primaryPlayer:)`](init(primaryplayer_)~758f18.md) — Creates an observer with a player item.
