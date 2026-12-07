---
title: "isHidden"
path: /documentation/coreaudio/audiohardwaredevice/ishidden
url: https://developer.apple.com/documentation/coreaudio/audiohardwaredevice/ishidden
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# isHidden

*Instance Property*

A Bool where true indicates that the device is not included in the normal list of devices provided by the system nor can it be the default device. Hidden devices can only be obtained from the system by UID.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var isHidden: Bool { get throws }
```
