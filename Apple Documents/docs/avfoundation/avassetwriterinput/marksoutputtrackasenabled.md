---
title: "marksOutputTrackAsEnabled"
path: /documentation/avfoundation/avassetwriterinput/marksoutputtrackasenabled
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/marksoutputtrackasenabled
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# marksOutputTrackAsEnabled

*Instance Property*

A Boolean value that indicates whether to enable a track in the output for playback and processing.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var marksOutputTrackAsEnabled: Bool { get set }
```

## Discussion

The default value is [`true`](../../swift/true.md). If the format you’re writing supports disabling tracks, you can disable a track by setting this value to [`false`](../../swift/false.md).

You can’t set this value after writing starts.

## See Also

### Configuring presentation

- [`naturalSize`](naturalsize.md) — The natural display dimensions of the output’s visual media.
- [`transform`](transform.md) — The transform to use for display of the output’s visual media.
- [`preferredVolume`](preferredvolume.md) — The volume to prefer for playback of the output’s audio data.
- [`mediaTimeScale`](mediatimescale.md) — The time scale of the track in the output file.
