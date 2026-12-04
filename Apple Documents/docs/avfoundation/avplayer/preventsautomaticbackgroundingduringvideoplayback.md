---
title: "preventsAutomaticBackgroundingDuringVideoPlayback"
path: /documentation/avfoundation/avplayer/preventsautomaticbackgroundingduringvideoplayback
url: https://developer.apple.com/documentation/avfoundation/avplayer/preventsautomaticbackgroundingduringvideoplayback
kind: property
module: AVFoundation
platforms: "visionOS 1.0+"
---

# preventsAutomaticBackgroundingDuringVideoPlayback

*Instance Property*

A Boolean value that indicates whether video playback prevents the system from automatically backgrounding the app.

**Availability:** visionOS 1.0+

```swift
nonisolated var preventsAutomaticBackgroundingDuringVideoPlayback: Bool { get set }
```

## Discussion

The default value is [`true`](../../swift/true.md), which indicates the system doesn’t automatically background an app while it’s actively playing video. A user may still choose to background an app.

## See Also

### Preventing sleep and backgrounding

- [`preventsDisplaySleepDuringVideoPlayback`](preventsdisplaysleepduringvideoplayback.md) — A Boolean value that indicates whether video playback prevents display and device sleep.
