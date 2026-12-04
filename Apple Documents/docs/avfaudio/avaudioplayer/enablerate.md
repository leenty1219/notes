---
title: "enableRate"
path: /documentation/avfaudio/avaudioplayer/enablerate
url: https://developer.apple.com/documentation/avfaudio/avaudioplayer/enablerate
kind: property
module: AVFAudio
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# enableRate

*Instance Property*

A Boolean value that indicates whether you can adjust the playback rate of the audio player.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 13.1+, macOS 10.8+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var enableRate: Bool { get set }
```

## Discussion

To enable modifying the player’s rate, set this property to [`true`](../../swift/true.md) after you create the player, but before you call [`prepareToPlay()`](preparetoplay().md).

## See Also

### Configuring playback settings

- [`volume`](volume.md) — The audio player’s volume relative to other audio output.
- [`setVolume(_:fadeDuration:)`](setvolume(__fadeduration_)~40e976.md) — Changes the audio player’s volume over a duration of time.
- [`pan`](pan.md) — The audio player’s stereo pan position.
- [`rate`](rate.md) — The audio player’s playback rate.
- [`numberOfLoops`](numberofloops.md) — The number of times the audio repeats playback.
