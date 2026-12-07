---
title: "interstitialEventWasUnscheduledErrorKey"
path: /documentation/avfoundation/avplayerinterstitialeventmonitor/interstitialeventwasunschedulederrorkey
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialeventmonitor/interstitialeventwasunschedulederrorkey
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# interstitialEventWasUnscheduledErrorKey

*Type Property*

The dictionary key to indicate whether the event that was unscheduled was due to an error.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class let interstitialEventWasUnscheduledErrorKey: String
```

## Discussion

The value corresponding to this key is of type NSError. This key only exists in the payload of AVPlayerInterstitialEventMonitorInterstitialEventWasUnscheduledNotification if the interstitial event was unscheduled due to an error.

## See Also

### Monitoring the event schedule

- [`events`](events.md) — The schedule of interstitial events.
- [`eventsDidChangeNotification`](eventsdidchangenotification.md) — A notification the system posts when the monitor’s schedule of interstitial events changes.
- [`interstitialEventWasUnscheduledNotification`](interstitialeventwasunschedulednotification.md) — A notification that is posted whenever an AVPlayerInterstitialEvent with loaded assets was unscheduled prior to playing.
- [`interstitialEventWasUnscheduledEventKey`](interstitialeventwasunscheduledeventkey.md) — The dictionary key for the AVPlayerInterstitialEvent that was unscheduled in the payload of the AVPlayerInterstitialEventMonitorInterstitialEventWasUnscheduledNotification.
- [`interstitialEventDidFinishNotification`](interstitialeventdidfinishnotification.md) — A notification that is posted whenever an AVPlayerInterstitialEvent finished playing.
- [`interstitialEventDidFinishEventKey`](interstitialeventdidfinisheventkey.md) — The dictionary key for the AVPlayerInterstitialEvent that finished playing in the payload of the AVPlayerInterstitialEventMonitorInterstitialEventDidFinishNotification.
- [`interstitialEventDidFinishPlayoutTimeKey`](interstitialeventdidfinishplayouttimekey.md) — The dictionary key for the playout time of the event that finished playing in the payload of the AVPlayerInterstitialEventMonitorInterstitialEventDidFinishNotification.
- [`interstitialEventDidFinishDidPlayEntireEventKey`](interstitialeventdidfinishdidplayentireeventkey.md) — The dictionary key to indicate whether the event that finished playing was fully played out in the payload of the AVPlayerInterstitialEventMonitorInterstitialEventDidFinishNotification.
