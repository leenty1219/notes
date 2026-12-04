---
title: "averagePower(forChannel:)"
path: /documentation/avfaudio/avaudiorecorder/averagepower(forchannel:)
url: https://developer.apple.com/documentation/avfaudio/avaudiorecorder/averagepower(forchannel:)
kind: method
module: AVFAudio
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+"
---

# averagePower(forChannel:)

*Instance Method*

Returns the average power, in decibels full-scale (dBFS), for an audio channel.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+

```swift
func averagePower(forChannel channelNumber: Int) -> Float
```

## Parameters

- `channelNumber`: The number of the channel that you want the average power value for.

## Return Value

The audio channel’s current average power.

## Discussion

Before asking the player for its average power value, you must call [`updateMeters()`](../avaudioplayer/updatemeters().md) to generate the latest data. The returned value ranges from `–160` dBFS, indicating minimum power, to 0 dBFS, indicating maximum power.

## See Also

### Managing audio-level metering

- [`isMeteringEnabled`](ismeteringenabled.md) — A Boolean value that indicates whether you’ve enabled the recorder to generate audio-level metering data.
- [`updateMeters()`](updatemeters().md) — Refreshes the average and peak power values for all channels of an audio recorder.
- [`peakPower(forChannel:)`](peakpower(forchannel_)~7a03ef.md) — Returns the peak power, in decibels full-scale (dBFS), for an audio channel.
