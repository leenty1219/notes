---
title: "preferredOutputChannelsForStereo"
path: /documentation/coreaudio/audiohardwaredevice/preferredoutputchannelsforstereo
url: https://developer.apple.com/documentation/coreaudio/audiohardwaredevice/preferredoutputchannelsforstereo
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# preferredOutputChannelsForStereo

*Instance Property*

An array of two UInt32s, the first for the left channel, the second for the right channel, that indicate the channel numbers to use for stereo output IO on the device.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var preferredOutputChannelsForStereo: [UInt32] { get throws }
```
