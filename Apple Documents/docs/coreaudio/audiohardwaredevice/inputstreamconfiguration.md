---
title: "inputStreamConfiguration"
path: /documentation/coreaudio/audiohardwaredevice/inputstreamconfiguration
url: https://developer.apple.com/documentation/coreaudio/audiohardwaredevice/inputstreamconfiguration
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# inputStreamConfiguration

*Instance Property*

This property returns the stream configuration of the device in an array of AudioBuffers (with the buffer data set to nil) which describes the list of streams and the number of channels in each stream. This corresponds to what will be passed into the IOProc.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var inputStreamConfiguration: [AudioBuffer] { get throws }
```
