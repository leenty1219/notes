---
title: "preventsAutomaticBackgroundingDuringVideoPlayback"
path: /documentation/avfoundation/avsamplebufferdisplaylayer/preventsautomaticbackgroundingduringvideoplayback
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferdisplaylayer/preventsautomaticbackgroundingduringvideoplayback
kind: property
module: AVFoundation
platforms: "visionOS 1.0+"
---

# preventsAutomaticBackgroundingDuringVideoPlayback

*Instance Property*

A Boolean value that indicates whether video playback prevents the system from automatically backgrounding an app.

**Availability:** visionOS 1.0+

```swift
var preventsAutomaticBackgroundingDuringVideoPlayback: Bool { get set }
```

## Discussion

The default value is [`true`](../../swift/true.md), which indicates the system doesn’t automatically background an app while playing video. The value of this property doesn’t prevent the user from backgrounding an app.

> **Note**
>
>  When enqueuing sample buffers for playback at the user’s request, set the value to [`true`](../../swift/true.md), and when video playback isn’t the user’s primary focus, set it to [`false`](../../swift/false.md).

## See Also

### Preventing backgrounding

- [`preventsDisplaySleepDuringVideoPlayback`](preventsdisplaysleepduringvideoplayback.md) — A Boolean value that indicates whether the layer prevents the system from sleeping during video playback.
