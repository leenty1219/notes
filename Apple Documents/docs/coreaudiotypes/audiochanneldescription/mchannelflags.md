---
title: "mChannelFlags"
path: /documentation/coreaudiotypes/audiochanneldescription/mchannelflags
url: https://developer.apple.com/documentation/coreaudiotypes/audiochanneldescription/mchannelflags
kind: property
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# mChannelFlags

*Instance Property*

The audio channel flags that indicate how to interpret the channel coordinates.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var mChannelFlags: AudioChannelFlags
```

## Discussion

See [Audio Channel Coordinates](../audio-channel-coordinates.md) for possible values.

## See Also

### Accessing the Data

- [`mChannelLabel`](mchannellabel.md) — A label that describes the audio channel.
- [`mCoordinates`](mcoordinates.md) — The coordinates that specify a precise speaker location.
- [`AudioChannelLabel`](../audiochannellabel.md) — Identifies how an audio data channel is to be used.
- [Audio Channel Coordinates](../audio-channel-coordinates.md) — Used in the `mChannelFlags` field of an [`AudioChannelDescription`](../audiochanneldescription.md) structure.
- [`AudioChannelFlags`](../audiochannelflags.md) — Constants that define the audio channel flags of an audio channel description.
- [Audio Channel Labels](../audio-channel-labels.md) — Channel labels for use in the `mChannelLabel` field of an [`AudioChannelDescription`](../audiochanneldescription.md) structure.
