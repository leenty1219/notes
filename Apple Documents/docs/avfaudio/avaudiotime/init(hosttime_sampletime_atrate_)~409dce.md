---
title: "init(hostTime:sampleTime:atRate:)"
path: /documentation/avfaudio/avaudiotime/init(hosttime:sampletime:atrate:)
url: https://developer.apple.com/documentation/avfaudio/avaudiotime/init(hosttime:sampletime:atrate:)
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(hostTime:sampleTime:atRate:)

*Initializer*

Creates an audio time object with the specified host time, sample time, and sample rate.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(hostTime: UInt64, sampleTime: AVAudioFramePosition, atRate sampleRate: Double)
```

## Parameters

- `hostTime`: The host time.
- `sampleTime`: The sample time.
- `sampleRate`: The sample rate.

## Return Value

A new [`AVAudioTime`](../avaudiotime.md) instance.

## See Also

### Creating an audio time instance

- [`init(audioTimeStamp:sampleRate:)`](init(audiotimestamp_samplerate_)~047737.md) — Creates an audio time object with the specified timestamp and sample rate.
- [`init(hostTime:)`](init(hosttime_)~58c33d.md) — Creates an audio time object with the specified host time.
- [`init(sampleTime:atRate:)`](init(sampletime_atrate_)~d02322.md) — Creates an audio time object with the specified timestamp and sample rate.
- [`extrapolateTime(fromAnchor:)`](extrapolatetime(fromanchor_)~55bbf2.md) — Creates an audio time object by converting between host time and sample time.
