---
title: "integratedTimeline"
path: /documentation/avfoundation/avplayeritem/integratedtimeline
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/integratedtimeline
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# integratedTimeline

*Instance Property*

An integrated timeline that represents the player item timing including its scheduled interstitial events.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
nonisolated var integratedTimeline: AVPlayerItemIntegratedTimeline { get }
```

## Discussion

The value is `nil` for player items in an interstitial player.

## See Also

### Configuring interstitial events

- [`automaticallyHandlesInterstitialEvents`](automaticallyhandlesinterstitialevents.md) — A Boolean value that indicates whether the player item automatically plays interstitial events according to server-side directives.
- [`translatesPlayerInterstitialEvents`](translatesplayerinterstitialevents.md) — A Boolean value that indicates whether the player translates interstitial events to interstitial time ranges.
- [`interstitialTimeRanges`](interstitialtimeranges.md) — An array of time ranges that identify interstitial content.
- [`template`](template.md) — The template player item that initializes this instance.
