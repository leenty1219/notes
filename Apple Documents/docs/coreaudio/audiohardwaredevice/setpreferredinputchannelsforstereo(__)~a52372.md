---
title: "setPreferredInputChannelsForStereo(_:)"
path: /documentation/coreaudio/audiohardwaredevice/setpreferredinputchannelsforstereo(_:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwaredevice/setpreferredinputchannelsforstereo(_:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# setPreferredInputChannelsForStereo(_:)

*Instance Method*

Set the preferredInputChannelsForStereo property.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func setPreferredInputChannelsForStereo(_ channels: [UInt32]) throws
```

## Parameters

- `channels`: An array of two UInt32s, the first for the left channel, the second for the right channel, that indicate the channel numbers to use for stereo input IO on the device.

## Discussion

There are no restrictions on the channel numbers that can be used.
