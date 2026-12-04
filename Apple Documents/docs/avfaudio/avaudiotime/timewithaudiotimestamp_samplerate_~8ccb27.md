---
title: "timeWithAudioTimeStamp:sampleRate:"
path: /documentation/avfaudio/avaudiotime/timewithaudiotimestamp:samplerate:
url: https://developer.apple.com/documentation/avfaudio/avaudiotime/timewithaudiotimestamp:samplerate:
kind: method
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# timeWithAudioTimeStamp:sampleRate:

*Type Method*

Creates an audio time object with the specified timestamp and sample rate.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) timeWithAudioTimeStamp:(const AudioTimeStamp *) ts sampleRate:(double) sampleRate;
```

## Parameters

- `ts`: The timestamp.
- `sampleRate`: The sample rate.

## Return Value

A new [`AVAudioTime`](../avaudiotime.md) instance.

## See Also

### Creating an audio time instance

- [`init(audioTimeStamp:sampleRate:)`](init(audiotimestamp_samplerate_)~047737.md) — Creates an audio time object with the specified timestamp and sample rate.
- [`init(hostTime:)`](init(hosttime_)~58c33d.md) — Creates an audio time object with the specified host time.
- [`init(hostTime:sampleTime:atRate:)`](init(hosttime_sampletime_atrate_)~409dce.md) — Creates an audio time object with the specified host time, sample time, and sample rate.
- [`init(sampleTime:atRate:)`](init(sampletime_atrate_)~d02322.md) — Creates an audio time object with the specified timestamp and sample rate.
- [`timeWithHostTime:sampleTime:atRate:`](timewithhosttime_sampletime_atrate_~c2bb60.md) — Creates an audio time object with the specified host time, sample time, and sample rate.
- [`timeWithSampleTime:atRate:`](timewithsampletime_atrate_~f5154d.md) — Creates an audio time object with the specified sample time and sample rate.
- [`timeWithHostTime:`](timewithhosttime_~ce1b28.md) — Creates an audio time object with the specified host time.
- [`extrapolateTime(fromAnchor:)`](extrapolatetime(fromanchor_)~55bbf2.md) — Creates an audio time object by converting between host time and sample time.
