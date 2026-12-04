---
title: "AudioFormatListItem"
path: /documentation/coreaudiotypes/audioformatlistitem
url: https://developer.apple.com/documentation/coreaudiotypes/audioformatlistitem
kind: struct
module: Core Audio Types
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# AudioFormatListItem

*Structure*

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct AudioFormatListItem
```

## Overview

This struct is used as output from the kAudioFormatProperty_FormatList property

```
            an AudioStreamBasicDescription
```

```
            an AudioChannelLayoutTag
```

## Topics

### Initializers

- [`init()`](audioformatlistitem/init().md)
- [`init(mASBD:mChannelLayoutTag:)`](audioformatlistitem/init(masbd_mchannellayouttag_)~9be599.md)

### Instance Properties

- [`mASBD`](audioformatlistitem/masbd.md)
- [`mChannelLayoutTag`](audioformatlistitem/mchannellayouttag.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Common Types

- [`AVAudioInteger`](avaudiointeger.md) — An integer type for audio operations.
- [`AVAudioUInteger`](avaudiouinteger.md) — An unsigned integer type for audio operations.
- [`AudioSessionID`](audiosessionid.md) — A unique identifier of an audio session.
- [`kAudioUnitSampleFractionBits`](kaudiounitsamplefractionbits.md) — The number of fractional bits in fixed-point samples.
- [`COREAUDIOTYPES_VERSION`](coreaudiotypes_version.md) — A value that represents the Core Audio Types version.
- [`AudioSampleType`](audiosampletype.md) — The canonical audio data sample type for input and output. *(deprecated)*
- [`AudioUnitSampleType`](audiounitsampletype.md) — The canonical audio data sample type for audio processing. *(deprecated)*
