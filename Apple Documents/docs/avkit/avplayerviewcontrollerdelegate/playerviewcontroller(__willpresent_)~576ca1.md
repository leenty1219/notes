---
title: "playerViewController(_:willPresent:)"
path: /documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:willpresent:)
url: https://developer.apple.com/documentation/avkit/avplayerviewcontrollerdelegate/playerviewcontroller(_:willpresent:)
kind: method
module: AVKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, tvOS 9.0+, visionOS 1.0+"
---

# playerViewController(_:willPresent:)

*Instance Method*

Tells the delegate when the player view controller is about to start playing a range of interstitial content.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, tvOS 9.0+, visionOS 1.0+

```swift
optional func playerViewController(_ playerViewController: AVPlayerViewController, willPresent interstitial: AVInterstitialTimeRange)
```

## Parameters

- `playerViewController`: The player view controller.
- `interstitial`: The time range of interstitial content that’s about to begin.

## Discussion

Interstitial content is material unrelated to the main content of a presentation that may have special playback options or requirements. For example, implement this method to record when a user begins viewing an advertisement, or to enable the player view controller’s [`requiresLinearPlayback`](../avplayerviewcontroller/requireslinearplayback.md) property to prevent skipping mandatory legal notices.

Use the [`interstitialTimeRanges`](../../avfoundation/avplayeritem/interstitialtimeranges.md) property to identify the time ranges of interstitial content in the media timeline.

## See Also

### Responding to interstitial content playback events

- [`playerViewController(_:didPresent:)`](playerviewcontroller(__didpresent_)~c93a59.md) — Tells the delegate when the player view controller finishes playing a range of interstitial content.
