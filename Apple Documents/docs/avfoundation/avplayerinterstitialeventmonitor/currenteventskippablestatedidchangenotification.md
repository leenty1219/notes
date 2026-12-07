---
title: "currentEventSkippableStateDidChangeNotification"
path: /documentation/avfoundation/avplayerinterstitialeventmonitor/currenteventskippablestatedidchangenotification
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialeventmonitor/currenteventskippablestatedidchangenotification
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# currentEventSkippableStateDidChangeNotification

*Type Property*

A notification that’s posted whenever the currentEventSkippableState of an AVPlayerInterstitialEventMonitor changes.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
class let currentEventSkippableStateDidChangeNotification: NSNotification.Name
```

## See Also

### Monitoring skipping

- [`currentEventSkippableStateDidChangeEventKey`](currenteventskippablestatedidchangeeventkey.md) — The dictionary key for the AVPlayerInterstitial event that had its skippable event state changed in the payload of the AVPlayerInterstitialEventMonitorCurrentEventSkippableStateDidChangeNotification.
- [`currentEventSkippableStateDidChangeStateKey`](currenteventskippablestatedidchangestatekey.md) — The dictionary key for the skippable event state in the payload of the AVPlayerInterstitialEventMonitorCurrentEventSkippableStateDidChangeNotification.
- [`currentEventSkippableStateDidChangeSkipControlLabelKey`](currenteventskippablestatedidchangeskipcontrollabelkey.md) — The dictionary key for the skip label of the event in the payload of the AVPlayerInterstitialEventMonitorCurrentEventSkippableStateDidChangeNotification.
- [`currentEventSkippedNotification`](currenteventskippednotification.md) — A notification that’s posted whenever an event was skipped via skip control.
- [`currentEventSkippedEventKey`](currenteventskippedeventkey.md) — The dictionary key for the AVPlayerInterstitialEvent that was skipped in the payload of the AVPlayerInterstitialEventMonitorCurrentEventSkippedNotification.
- [`currentEventSkipControlLabel`](currenteventskipcontrollabel.md) — The skip control label for the currentEvent.
- [`currentEventSkippableState`](currenteventskippablestate.md) — The skippable event state for the currentEvent.
