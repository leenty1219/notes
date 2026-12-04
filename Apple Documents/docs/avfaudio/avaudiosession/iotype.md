---
title: "AVAudioSession.IOType"
path: /documentation/avfaudio/avaudiosession/iotype
url: https://developer.apple.com/documentation/avfaudio/avaudiosession/iotype
kind: enum
module: AVFAudio
platforms: "iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS"
---

# AVAudioSession.IOType

*Enumeration*

Constant values used to specify the audio session’s aggregated I/O behavior.

**Availability:** iOS, iPadOS, Mac Catalyst, tvOS, visionOS, watchOS

```swift
enum IOType
```

## Overview

Starting in iOS 10, apps that use [`AVCaptureSession`](../../avfoundation/avcapturesession.md) on iPad and iPhone devices, and support taking Live Photos, have nonaggregated audio I/O unless the app opts out by setting its I/O type to [`AVAudioSession.IOType.aggregated`](iotype/aggregated.md). With nonaggregated audio I/O, the system uses separate threads to service audio I/O for input and output directions.

In cases with nonaggregated I/O, the sample rate and I/O buffer duration properties map to the output audio device. In this scenario, the input and output audio hardware may be running at different sample rates and with different I/O buffer durations. If any of the following are true about your app, set the I/O type to [`AVAudioSession.IOType.aggregated`](iotype/aggregated.md):

- It requires that input and output audio be presented in the same real-time I/O callback.
- It requires that input and output audio have the same sample rate or I/O buffer duration.
- It requires the ability to set a preferred sample rate or I/O buffer duration for audio input.

Apps that don’t use [`AVCaptureSession`](../../avfoundation/avcapturesession.md), but do use the [`playAndRecord`](category-swift.struct/playandrecord.md) category, continue to have aggregated audio I/O, as in previous versions of iOS.

## Topics

### Creating an I/O type

- [`init(rawValue:)`](iotype/init(rawvalue_)~856649.md)

### Choosing an I/O type

- [`AVAudioSession.IOType.notSpecified`](iotype/notspecified.md) — The default audio session I/O type.
- [`AVAudioSession.IOType.aggregated`](iotype/aggregated.md) — An I/O type that indicates if audio input and output should be presented in the same realtime I/O callback.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Setting the aggregated I/O preference

- [`setAggregatedIOPreference(_:)`](setaggregatediopreference(__)~d02302.md) — Sets the audio session’s aggregated I/O configuration preference.
