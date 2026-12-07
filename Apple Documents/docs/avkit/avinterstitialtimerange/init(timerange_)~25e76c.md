---
title: "init(timeRange:)"
path: /documentation/avkit/avinterstitialtimerange/init(timerange:)
url: https://developer.apple.com/documentation/avkit/avinterstitialtimerange/init(timerange:)
kind: init
module: AVKit
platforms: "tvOS 9.0+"
---

# init(timeRange:)

*Initializer*

Initializes an interstitial time range object with the specified time range.

**Availability:** tvOS 9.0+

```swift
init(timeRange: CMTimeRange)
```

## Parameters

- `timeRange`: The time range to designate as interstitial content.

## Return Value

A new interstitial time range object.

## Discussion

To associate interstitial time ranges with an asset for playback, use the [`interstitialTimeRanges`](../../avfoundation/avplayeritem/interstitialtimeranges.md) property of an [`AVPlayerItem`](../../avfoundation/avplayeritem.md) object.
