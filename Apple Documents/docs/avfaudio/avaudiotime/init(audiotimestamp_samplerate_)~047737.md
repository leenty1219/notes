---
title: "init(audioTimeStamp:sampleRate:)"
path: /documentation/avfaudio/avaudiotime/init(audiotimestamp:samplerate:)
url: https://developer.apple.com/documentation/avfaudio/avaudiotime/init(audiotimestamp:samplerate:)
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(audioTimeStamp:sampleRate:)

*Initializer*

Creates an audio time object with the specified timestamp and sample rate.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(audioTimeStamp ts: UnsafePointer<AudioTimeStamp>, sampleRate: Double)
```

## Parameters

- `ts`: The timestamp.
- `sampleRate`: The sample rate.

## Return Value

A new [`AVAudioTime`](../avaudiotime.md) instance.

## See Also

### Creating an audio time instance

- [`init(hostTime:)`](init(hosttime_)~58c33d.md) — Creates an audio time object with the specified host time.
- [`init(hostTime:sampleTime:atRate:)`](init(hosttime_sampletime_atrate_)~409dce.md) — Creates an audio time object with the specified host time, sample time, and sample rate.
- [`init(sampleTime:atRate:)`](init(sampletime_atrate_)~d02322.md) — Creates an audio time object with the specified timestamp and sample rate.
- [`extrapolateTime(fromAnchor:)`](extrapolatetime(fromanchor_)~55bbf2.md) — Creates an audio time object by converting between host time and sample time.
