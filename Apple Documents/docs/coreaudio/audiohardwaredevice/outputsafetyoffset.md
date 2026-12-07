---
title: "outputSafetyOffset"
path: /documentation/coreaudio/audiohardwaredevice/outputsafetyoffset
url: https://developer.apple.com/documentation/coreaudio/audiohardwaredevice/outputsafetyoffset
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# outputSafetyOffset

*Instance Property*

An Int whose value indicates the number for frames ahead of the current hardware position that is safe to do IO.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var outputSafetyOffset: Int { get throws }
```
