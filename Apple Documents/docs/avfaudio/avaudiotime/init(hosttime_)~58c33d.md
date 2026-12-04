---
title: "init(hostTime:)"
path: /documentation/avfaudio/avaudiotime/init(hosttime:)
url: https://developer.apple.com/documentation/avfaudio/avaudiotime/init(hosttime:)
kind: init
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(hostTime:)

*Initializer*

Creates an audio time object with the specified host time.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(hostTime: UInt64)
```

## Parameters

- `hostTime`: The host time.

## Return Value

A new [`AVAudioTime`](../avaudiotime.md) instance.

## See Also

### Creating an audio time instance

- [`init(audioTimeStamp:sampleRate:)`](init(audiotimestamp_samplerate_)~047737.md) — Creates an audio time object with the specified timestamp and sample rate.
- [`init(hostTime:sampleTime:atRate:)`](init(hosttime_sampletime_atrate_)~409dce.md) — Creates an audio time object with the specified host time, sample time, and sample rate.
- [`init(sampleTime:atRate:)`](init(sampletime_atrate_)~d02322.md) — Creates an audio time object with the specified timestamp and sample rate.
- [`extrapolateTime(fromAnchor:)`](extrapolatetime(fromanchor_)~55bbf2.md) — Creates an audio time object by converting between host time and sample time.
