---
title: "noCue"
path: /documentation/avfoundation/avplayerinterstitialevent/cue-swift.struct/nocue
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialevent/cue-swift.struct/nocue
kind: property
module: AVFoundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# noCue

*Type Property*

A cue that indicates that playback starts at the interstitial event time or date.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
static let noCue: AVPlayerInterstitialEvent.Cue
```

## See Also

### Cues

- [`joinCue`](joincue.md) — A cue that indicates that playback occurs before starting primary playback, regardless of initial primary playback position.
- [`leaveCue`](leavecue.md) — A cue that indicates event playback occurs after primary playback ends without error, either at the end of the primary asset or at the client-specified forward playback end time.
