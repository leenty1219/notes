---
title: "setVolume(_:fadeDuration:)"
path: /documentation/avfaudio/avaudioplayer/setvolume(_:fadeduration:)
url: https://developer.apple.com/documentation/avfaudio/avaudioplayer/setvolume(_:fadeduration:)
kind: method
module: AVFAudio
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# setVolume(_:fadeDuration:)

*Instance Method*

Changes the audio player’s volume over a duration of time.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func setVolume(_ volume: Float, fadeDuration duration: TimeInterval)
```

## Parameters

- `volume`: The target volume.
- `duration`: The duration, in seconds, over which to fade the volume.

## See Also

### Configuring playback settings

- [`volume`](volume.md) — The audio player’s volume relative to other audio output.
- [`pan`](pan.md) — The audio player’s stereo pan position.
- [`enableRate`](enablerate.md) — A Boolean value that indicates whether you can adjust the playback rate of the audio player.
- [`rate`](rate.md) — The audio player’s playback rate.
- [`numberOfLoops`](numberofloops.md) — The number of times the audio repeats playback.
