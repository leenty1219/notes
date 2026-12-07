---
title: "mediaTimeScale"
path: /documentation/avfoundation/avassetwriterinput/mediatimescale
url: https://developer.apple.com/documentation/avfoundation/avassetwriterinput/mediatimescale
kind: property
module: AVFoundation
platforms: "iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+"
---

# mediaTimeScale

*Instance Property*

The time scale of the track in the output file.

**Availability:** iOS 4.3+, iPadOS 4.3+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+

```swift
var mediaTimeScale: CMTimeScale { get set }
```

## Discussion

The default value is `0`, which indicates that the input chooses an appropriate value, if applicable. It’s an error to set this value if the input’s media type is [`audio`](../avmediatype/audio.md).

You can’t set this value after writing starts.

## See Also

### Configuring presentation

- [`naturalSize`](naturalsize.md) — The natural display dimensions of the output’s visual media.
- [`transform`](transform.md) — The transform to use for display of the output’s visual media.
- [`preferredVolume`](preferredvolume.md) — The volume to prefer for playback of the output’s audio data.
- [`marksOutputTrackAsEnabled`](marksoutputtrackasenabled.md) — A Boolean value that indicates whether to enable a track in the output for playback and processing.
