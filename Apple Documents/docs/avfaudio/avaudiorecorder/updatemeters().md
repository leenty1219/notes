---
title: "updateMeters()"
path: /documentation/avfaudio/avaudiorecorder/updatemeters()
url: https://developer.apple.com/documentation/avfaudio/avaudiorecorder/updatemeters()
kind: method
module: AVFAudio
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+"
---

# updateMeters()

*Instance Method*

Refreshes the average and peak power values for all channels of an audio recorder.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+

```swift
func updateMeters()
```

## Discussion

Call this method to update the level meter data before calling [`averagePower(forChannel:)`](averagepower(forchannel_)~530081.md) or [`peakPower(forChannel:)`](peakpower(forchannel_)~7a03ef.md).

## See Also

### Managing audio-level metering

- [`isMeteringEnabled`](ismeteringenabled.md) — A Boolean value that indicates whether you’ve enabled the recorder to generate audio-level metering data.
- [`averagePower(forChannel:)`](averagepower(forchannel_)~530081.md) — Returns the average power, in decibels full-scale (dBFS), for an audio channel.
- [`peakPower(forChannel:)`](peakpower(forchannel_)~7a03ef.md) — Returns the peak power, in decibels full-scale (dBFS), for an audio channel.
