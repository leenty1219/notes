---
title: "preferredInputChannelsForStereo"
path: /documentation/coreaudio/audiohardwaredevice/preferredinputchannelsforstereo
url: https://developer.apple.com/documentation/coreaudio/audiohardwaredevice/preferredinputchannelsforstereo
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# preferredInputChannelsForStereo

*Instance Property*

An array of two UInt32s, the first for the left channel, the second for the right channel, that indicate the channel numbers to use for stereo input IO on the device.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var preferredInputChannelsForStereo: [UInt32] { get throws }
```
