---
title: "activeSubdevices"
path: /documentation/coreaudio/audiohardwareaggregatedevice/activesubdevices
url: https://developer.apple.com/documentation/coreaudio/audiohardwareaggregatedevice/activesubdevices
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# activeSubdevices

*Instance Property*

An array of AudioHardwareClocks for all the active subdevices in the aggregate device.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var activeSubdevices: [AudioHardwareClock] { get throws }
```
