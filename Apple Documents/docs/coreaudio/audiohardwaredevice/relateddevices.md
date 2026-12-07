---
title: "relatedDevices"
path: /documentation/coreaudio/audiohardwaredevice/relateddevices
url: https://developer.apple.com/documentation/coreaudio/audiohardwaredevice/relateddevices
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# relatedDevices

*Instance Property*

An array of AudioHardwareDevices for devices related to the device. For IOAudio-based devices, devices are related if they share the same IOAudioDevice object.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var relatedDevices: [AudioHardwareDevice] { get throws }
```
