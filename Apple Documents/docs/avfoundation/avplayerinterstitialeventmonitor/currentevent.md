---
title: "currentEvent"
path: /documentation/avfoundation/avplayerinterstitialeventmonitor/currentevent
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialeventmonitor/currentevent
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# currentEvent

*Instance Property*

The current interstitial event.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
var currentEvent: AVPlayerInterstitialEvent? { get }
```

## Discussion

The value is `nil` when primary content is playing.

## See Also

### Monitoring the current event

- [`currentEventDidChangeNotification`](currenteventdidchangenotification.md) — A notification the system posts when the monitor’s current interstitial event changes.
