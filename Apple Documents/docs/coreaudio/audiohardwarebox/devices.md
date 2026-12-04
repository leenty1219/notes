---
title: "devices"
path: /documentation/coreaudio/audiohardwarebox/devices
url: https://developer.apple.com/documentation/coreaudio/audiohardwarebox/devices
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# devices

*Instance Property*

An array of AudioHardwareDevices that represent all the device objects that came out of the given box. Note that until a box is enabled, this list will be empty.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var devices: [AudioHardwareDevice] { get throws }
```
