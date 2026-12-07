---
title: "pan"
path: /documentation/avfaudio/avaudioplayer/pan
url: https://developer.apple.com/documentation/avfaudio/avaudioplayer/pan
kind: property
module: AVFAudio
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# pan

*Instance Property*

The audio player’s stereo pan position.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var pan: Float { get set }
```

## Discussion

Set this property value to position the audio in the stereo field. Use a value of `-1.0` to indicate full left, `1.0` for full right, and `0.0` for center.

## See Also

### Configuring playback settings

- [`volume`](volume.md) — The audio player’s volume relative to other audio output.
- [`setVolume(_:fadeDuration:)`](setvolume(__fadeduration_)~40e976.md) — Changes the audio player’s volume over a duration of time.
- [`enableRate`](enablerate.md) — A Boolean value that indicates whether you can adjust the playback rate of the audio player.
- [`rate`](rate.md) — The audio player’s playback rate.
- [`numberOfLoops`](numberofloops.md) — The number of times the audio repeats playback.
