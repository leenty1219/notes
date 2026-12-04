---
title: "setPreferredOutputChannelsForStereo(_:)"
path: /documentation/coreaudio/audiohardwaredevice/setpreferredoutputchannelsforstereo(_:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwaredevice/setpreferredoutputchannelsforstereo(_:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# setPreferredOutputChannelsForStereo(_:)

*Instance Method*

Set the preferredOutputChannelsForStereo property.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func setPreferredOutputChannelsForStereo(_ channels: [UInt32]) throws
```

## Parameters

- `channels`: An array of two UInt32s, the first for the left channel, the second for the right channel, that indicate the channel numbers to use for stereo output IO on the device.

## Discussion

There are no restrictions on the channel numbers that can be used.
