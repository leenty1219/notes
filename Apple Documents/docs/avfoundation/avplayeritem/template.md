---
title: "template"
path: /documentation/avfoundation/avplayeritem/template
url: https://developer.apple.com/documentation/avfoundation/avplayeritem/template
kind: property
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# template

*Instance Property*

The template player item that initializes this instance.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
nonisolated var template: AVPlayerItem? { get }
```

## See Also

### Configuring interstitial events

- [`integratedTimeline`](integratedtimeline.md) — An integrated timeline that represents the player item timing including its scheduled interstitial events.
- [`automaticallyHandlesInterstitialEvents`](automaticallyhandlesinterstitialevents.md) — A Boolean value that indicates whether the player item automatically plays interstitial events according to server-side directives.
- [`translatesPlayerInterstitialEvents`](translatesplayerinterstitialevents.md) — A Boolean value that indicates whether the player translates interstitial events to interstitial time ranges.
- [`interstitialTimeRanges`](interstitialtimeranges.md) — An array of time ranges that identify interstitial content.
