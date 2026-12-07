---
title: "providesPreciseDurationAndTiming"
path: /documentation/avfoundation/avcomposition/providesprecisedurationandtiming
url: https://developer.apple.com/documentation/avfoundation/avcomposition/providesprecisedurationandtiming
kind: property
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# providesPreciseDurationAndTiming

*Instance Property*

A Boolean value that indicates whether the asset provides precise duration and timing.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var providesPreciseDurationAndTiming: Bool { get }
```

## Discussion

This property value is [`true`](../../swift/true.md) if you initialized the asset with the [`AVURLAssetPreferPreciseDurationAndTimingKey`](../avurlassetpreferprecisedurationandtimingkey.md) initialization option, otherwise it’s [`false`](../../swift/false.md).

## See Also

### Accessing duration and timing

- [`duration`](duration.md) — A time value that indicates the asset’s duration.
- [`minimumTimeOffsetFromLive`](minimumtimeoffsetfromlive.md) — A time value that indicates how closely playback follows the latest live stream content.
