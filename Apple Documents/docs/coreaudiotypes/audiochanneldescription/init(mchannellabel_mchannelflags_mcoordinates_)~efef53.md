---
title: "init(mChannelLabel:mChannelFlags:mCoordinates:)"
path: /documentation/coreaudiotypes/audiochanneldescription/init(mchannellabel:mchannelflags:mcoordinates:)
url: https://developer.apple.com/documentation/coreaudiotypes/audiochanneldescription/init(mchannellabel:mchannelflags:mcoordinates:)
kind: init
module: Core Audio Types
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(mChannelLabel:mChannelFlags:mCoordinates:)

*Initializer*

Creates a channel description with a label, flags, and coordinates.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(mChannelLabel: AudioChannelLabel, mChannelFlags: AudioChannelFlags, mCoordinates: (Float32, Float32, Float32))
```

## Parameters

- `mChannelLabel`: A label for the chanel.
- `mChannelFlags`: The flags to set for a channel.
- `mCoordinates`: The coordinates.

## See Also

### Creating a Channel Description

- [`init()`](init().md) — Creates an empty channel description.
