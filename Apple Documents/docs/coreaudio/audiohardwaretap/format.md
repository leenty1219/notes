---
title: "format"
path: /documentation/coreaudio/audiohardwaretap/format
url: https://developer.apple.com/documentation/coreaudio/audiohardwaretap/format
kind: property
module: Core Audio
platforms: "macOS 15.0+"
---

# format

*Instance Property*

An AudioStreamBasicDescription that describes the current data format for the tap. This is the format of the data that will be accessible in any aggregate device that contains the tap.

**Availability:** macOS 15.0+

```swift
var format: AudioStreamBasicDescription { get throws }
```
