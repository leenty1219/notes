---
title: "interstitialEventDidFinishDidPlayEntireEventKey"
path: /documentation/avfoundation/avplayerinterstitialeventmonitor/interstitialeventdidfinishdidplayentireeventkey
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialeventmonitor/interstitialeventdidfinishdidplayentireeventkey
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# interstitialEventDidFinishDidPlayEntireEventKey

*Type Property*

The dictionary key to indicate whether the event that finished playing was fully played out in the payload of the AVPlayerInterstitialEventMonitorInterstitialEventDidFinishNotification.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class let interstitialEventDidFinishDidPlayEntireEventKey: String
```

## Discussion

The value corresponding to this key is of type NSNumber with a BOOL value.

## See Also

### Monitoring the event schedule

- [`events`](events.md) — The schedule of interstitial events.
- [`eventsDidChangeNotification`](eventsdidchangenotification.md) — A notification the system posts when the monitor’s schedule of interstitial events changes.
- [`interstitialEventWasUnscheduledNotification`](interstitialeventwasunschedulednotification.md) — A notification that is posted whenever an AVPlayerInterstitialEvent with loaded assets was unscheduled prior to playing.
- [`interstitialEventWasUnscheduledEventKey`](interstitialeventwasunscheduledeventkey.md) — The dictionary key for the AVPlayerInterstitialEvent that was unscheduled in the payload of the AVPlayerInterstitialEventMonitorInterstitialEventWasUnscheduledNotification.
- [`interstitialEventWasUnscheduledErrorKey`](interstitialeventwasunschedulederrorkey.md) — The dictionary key to indicate whether the event that was unscheduled was due to an error.
- [`interstitialEventDidFinishNotification`](interstitialeventdidfinishnotification.md) — A notification that is posted whenever an AVPlayerInterstitialEvent finished playing.
- [`interstitialEventDidFinishEventKey`](interstitialeventdidfinisheventkey.md) — The dictionary key for the AVPlayerInterstitialEvent that finished playing in the payload of the AVPlayerInterstitialEventMonitorInterstitialEventDidFinishNotification.
- [`interstitialEventDidFinishPlayoutTimeKey`](interstitialeventdidfinishplayouttimekey.md) — The dictionary key for the playout time of the event that finished playing in the payload of the AVPlayerInterstitialEventMonitorInterstitialEventDidFinishNotification.
