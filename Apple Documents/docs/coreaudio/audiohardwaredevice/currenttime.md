---
title: "currentTime"
path: /documentation/coreaudio/audiohardwaredevice/currenttime
url: https://developer.apple.com/documentation/coreaudio/audiohardwaredevice/currenttime
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# currentTime

*Instance Property*

An AudioTimeStamp containing the current time from the device.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var currentTime: AudioTimeStamp { get throws }
```

## Discussion

Note that the device has to be running.
