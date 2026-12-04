---
title: "isMeteringEnabled"
path: /documentation/avfaudio/avaudiorecorder/ismeteringenabled
url: https://developer.apple.com/documentation/avfaudio/avaudiorecorder/ismeteringenabled
kind: property
module: AVFAudio
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+"
---

# isMeteringEnabled

*Instance Property*

A Boolean value that indicates whether you’ve enabled the recorder to generate audio-level metering data.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+, watchOS 4.0+

```swift
var isMeteringEnabled: Bool { get set }
```

## Discussion

By default, the recorder doesn’t generate audio-level metering data. Because metering uses computing resources, enable it only if you intend to use it.

## See Also

### Managing audio-level metering

- [`updateMeters()`](updatemeters().md) — Refreshes the average and peak power values for all channels of an audio recorder.
- [`averagePower(forChannel:)`](averagepower(forchannel_)~530081.md) — Returns the average power, in decibels full-scale (dBFS), for an audio channel.
- [`peakPower(forChannel:)`](peakpower(forchannel_)~7a03ef.md) — Returns the peak power, in decibels full-scale (dBFS), for an audio channel.
