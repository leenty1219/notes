---
title: "AudioStreamRangedDescription"
path: /documentation/coreaudio/audiostreamrangeddescription
url: https://developer.apple.com/documentation/coreaudio/audiostreamrangeddescription
kind: struct
module: Core Audio
platforms: "Mac Catalyst, macOS"
---

# AudioStreamRangedDescription

*Structure*

This structure allows a specific sample rate range to be associated with an AudioStreamBasicDescription that specifies its sample rate as kAudioStreamAnyRate.

**Availability:** Mac Catalyst, macOS

```swift
struct AudioStreamRangedDescription
```

## Overview

Note that this structure is only used to describe the the available formats for a stream. It is not used for the current format.

- **`mFormat`**: The AudioStreamBasicDescription that describes the format of the stream. Note that the mSampleRate field of the structure will be the same as the the values in mSampleRateRange when only a single sample rate is supported. It will be kAudioStreamAnyRate when there is a range with more elements.
- **`mSampleRateRange`**: The AudioValueRange that describes the minimum and maximum sample rate for the stream. If the mSampleRate field of mFormat is kAudioStreamAnyRate the format supports the range of sample rates described by this structure. Otherwise, the minimum will be the same as the maximum which will be the same as the mSampleRate field of mFormat.

## Topics

### Initializers

- [`init()`](audiostreamrangeddescription/init().md)
- [`init(mFormat:mSampleRateRange:)`](audiostreamrangeddescription/init(mformat_msampleraterange_)~c86427.md)

### Instance Properties

- [`mFormat`](audiostreamrangeddescription/mformat.md)
- [`mSampleRateRange`](audiostreamrangeddescription/msampleraterange.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Structures

- [`AudioHardwareIOProcStreamUsage`](audiohardwareioprocstreamusage.md) — This structure describes which streams a given AudioDeviceIOProc will use. It is used in conjunction with kAudioDevicePropertyIOProcStreamUsage.
- [`AudioObjectPropertyAddress`](audioobjectpropertyaddress.md) — An AudioObjectPropertyAddress collects the three parts that identify a specific property together in a struct for easy transmission.
- [`UnsafeMutableAudioBufferListPointer`](unsafemutableaudiobufferlistpointer.md) — A wrapper for a pointer to an `AudioBufferList`.
