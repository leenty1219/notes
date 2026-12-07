---
title: "subdevices"
path: /documentation/coreaudio/audiohardwareaggregatedevice/subdevices
url: https://developer.apple.com/documentation/coreaudio/audiohardwareaggregatedevice/subdevices
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# subdevices

*Instance Property*

An array of AudioHardwareClocks representing all the devices and clocks, active or inactive, contained in the aggregate device. The order of the items in the array is significant and is used to determine the order of the streams of the aggregate device.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var subdevices: [AudioHardwareClock] { get throws }
```
