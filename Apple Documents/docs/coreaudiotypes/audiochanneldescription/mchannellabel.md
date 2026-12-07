---
title: "mChannelLabel"
path: /documentation/coreaudiotypes/audiochanneldescription/mchannellabel
url: https://developer.apple.com/documentation/coreaudiotypes/audiochanneldescription/mchannellabel
kind: property
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# mChannelLabel

*Instance Property*

A label that describes the audio channel.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var mChannelLabel: AudioChannelLabel
```

## See Also

### Accessing the Data

- [`mChannelFlags`](mchannelflags.md) — The audio channel flags that indicate how to interpret the channel coordinates.
- [`mCoordinates`](mcoordinates.md) — The coordinates that specify a precise speaker location.
- [`AudioChannelLabel`](../audiochannellabel.md) — Identifies how an audio data channel is to be used.
- [Audio Channel Coordinates](../audio-channel-coordinates.md) — Used in the `mChannelFlags` field of an [`AudioChannelDescription`](../audiochanneldescription.md) structure.
- [`AudioChannelFlags`](../audiochannelflags.md) — Constants that define the audio channel flags of an audio channel description.
- [Audio Channel Labels](../audio-channel-labels.md) — Channel labels for use in the `mChannelLabel` field of an [`AudioChannelDescription`](../audiochanneldescription.md) structure.
