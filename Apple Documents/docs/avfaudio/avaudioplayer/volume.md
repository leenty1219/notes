---
title: "volume"
path: /documentation/avfaudio/avaudioplayer/volume
url: https://developer.apple.com/documentation/avfaudio/avaudioplayer/volume
kind: property
module: AVFAudio
platforms: "iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# volume

*Instance Property*

The audio player’s volume relative to other audio output.

**Availability:** iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var volume: Float { get set }
```

## Discussion

This property supports values ranging from `0.0` for silence to `1.0` for full volume.

## See Also

### Configuring playback settings

- [`setVolume(_:fadeDuration:)`](setvolume(__fadeduration_)~40e976.md) — Changes the audio player’s volume over a duration of time.
- [`pan`](pan.md) — The audio player’s stereo pan position.
- [`enableRate`](enablerate.md) — A Boolean value that indicates whether you can adjust the playback rate of the audio player.
- [`rate`](rate.md) — The audio player’s playback rate.
- [`numberOfLoops`](numberofloops.md) — The number of times the audio repeats playback.
