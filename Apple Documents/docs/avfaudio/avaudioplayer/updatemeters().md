---
title: "updateMeters()"
path: /documentation/avfaudio/avaudioplayer/updatemeters()
url: https://developer.apple.com/documentation/avfaudio/avaudioplayer/updatemeters()
kind: method
module: AVFAudio
platforms: "iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# updateMeters()

*Instance Method*

Refreshes the average and peak power values for all channels of an audio player.

**Availability:** iOS 2.2+, iPadOS 2.2+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
func updateMeters()
```

## See Also

### Managing audio-level metering

- [`isMeteringEnabled`](ismeteringenabled.md) — A Boolean value that indicates whether the player is able to generate audio-level metering data.
- [`averagePower(forChannel:)`](averagepower(forchannel_)~530081.md) — Returns the average power, in decibels full-scale (dBFS), for an audio channel.
- [`peakPower(forChannel:)`](peakpower(forchannel_)~7a03ef.md) — Returns the peak power, in decibels full-scale (dBFS), for an audio channel.
