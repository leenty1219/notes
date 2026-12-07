---
title: "peakPower(forChannel:)"
path: /documentation/avfaudio/avaudiorecorder/peakpower(forchannel:)
url: https://developer.apple.com/documentation/avfaudio/avaudiorecorder/peakpower(forchannel:)
kind: method
module: AVFAudio
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+"
---

# peakPower(forChannel:)

*Instance Method*

Returns the peak power, in decibels full-scale (dBFS), for an audio channel.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+

```swift
func peakPower(forChannel channelNumber: Int) -> Float
```

## Parameters

- `channelNumber`: The number of the channel that you want the peak power value for.

## Return Value

The audio channel’s current peak power.

## Discussion

Before asking the player for its peak power value, you must call [`updateMeters()`](../avaudioplayer/updatemeters().md) to generate the latest data. The returned value ranges from `–160` dBFS, indicating minimum power, to 0 dBFS, indicating maximum power.

## See Also

### Managing audio-level metering

- [`isMeteringEnabled`](ismeteringenabled.md) — A Boolean value that indicates whether you’ve enabled the recorder to generate audio-level metering data.
- [`updateMeters()`](updatemeters().md) — Refreshes the average and peak power values for all channels of an audio recorder.
- [`averagePower(forChannel:)`](averagepower(forchannel_)~530081.md) — Returns the average power, in decibels full-scale (dBFS), for an audio channel.
