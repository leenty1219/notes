---
title: "videoFrameRateRangeForReactionEffectsInProgress"
path: /documentation/avfoundation/avcapturedevice/format/videoframeraterangeforreactioneffectsinprogress
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/videoframeraterangeforreactioneffectsinprogress
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# videoFrameRateRangeForReactionEffectsInProgress

*Instance Property*

Indicates the minimum and maximum frame rates available when a reaction effect runs.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
var videoFrameRateRangeForReactionEffectsInProgress: AVFrameRateRange? { get }
```

## Discussion

Unlike other video effects, enabling reaction effects doesn’t limit the stream’s frame rate because most of the time the system isn’t rendering the effect. The frame rate only ramps down when the system renders a reaction on the stream.

## See Also

### Determining reaction effects support

- [`reactionEffectsSupported`](reactioneffectssupported.md) — A Boolean value that indicates whether the device supports reaction effects.
