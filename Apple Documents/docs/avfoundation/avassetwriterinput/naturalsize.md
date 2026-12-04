---
title: "naturalSize"
path: /documentation/avfoundation/avassetwriterinput/naturalsize
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/naturalsize
kind: property
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# naturalSize

*Instance Property*

The natural display dimensions of the output’s visual media.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
var naturalSize: CGSize { get set }
```

## Discussion

The default value is [`CGSizeZero`](../../coregraphics/cgsizezero.md), which indicates the system sets the natural size according to the dimensions of the output track’s format descriptions.

You can’t set this value after writing starts.

## See Also

### Configuring presentation

- [`transform`](transform.md) — The transform to use for display of the output’s visual media.
- [`preferredVolume`](preferredvolume.md) — The volume to prefer for playback of the output’s audio data.
- [`mediaTimeScale`](mediatimescale.md) — The time scale of the track in the output file.
- [`marksOutputTrackAsEnabled`](marksoutputtrackasenabled.md) — A Boolean value that indicates whether to enable a track in the output for playback and processing.
