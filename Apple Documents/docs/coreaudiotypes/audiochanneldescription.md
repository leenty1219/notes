---
title: "AudioChannelDescription"
path: /documentation/coreaudiotypes/audiochanneldescription
url: https://developer.apple.com/documentation/coreaudiotypes/audiochanneldescription
kind: struct
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# AudioChannelDescription

*Structure*

A structure that describes a channel of audio data.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
struct AudioChannelDescription
```

## Topics

### Creating a Channel Description

- [`init()`](audiochanneldescription/init().md) — Creates an empty channel description.
- [`init(mChannelLabel:mChannelFlags:mCoordinates:)`](audiochanneldescription/init(mchannellabel_mchannelflags_mcoordinates_)~efef53.md) — Creates a channel description with a label, flags, and coordinates.

### Accessing the Data

- [`mChannelFlags`](audiochanneldescription/mchannelflags.md) — The audio channel flags that indicate how to interpret the channel coordinates.
- [`mChannelLabel`](audiochanneldescription/mchannellabel.md) — A label that describes the audio channel.
- [`mCoordinates`](audiochanneldescription/mcoordinates.md) — The coordinates that specify a precise speaker location.
- [`AudioChannelLabel`](audiochannellabel.md) — Identifies how an audio data channel is to be used.
- [Audio Channel Coordinates](audio-channel-coordinates.md) — Used in the `mChannelFlags` field of an [`AudioChannelDescription`](audiochanneldescription.md) structure.
- [`AudioChannelFlags`](audiochannelflags.md) — Constants that define the audio channel flags of an audio channel description.
- [Audio Channel Labels](audio-channel-labels.md) — Channel labels for use in the `mChannelLabel` field of an [`AudioChannelDescription`](audiochanneldescription.md) structure.

### Operators

- [`==(_:_:)`](audiochanneldescription/==(____)~01cdb1.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.

## See Also

### Channels

- [`AudioChannelLayout`](audiochannellayout.md) — A structure that specifies a channel layout in a file or in hardware.
