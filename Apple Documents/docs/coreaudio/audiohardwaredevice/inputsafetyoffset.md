---
title: "inputSafetyOffset"
path: /documentation/coreaudio/audiohardwaredevice/inputsafetyoffset
url: https://developer.apple.com/documentation/coreaudio/audiohardwaredevice/inputsafetyoffset
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# inputSafetyOffset

*Instance Property*

An Int whose value indicates the number of frames behind the current hardware position that is safe to do IO.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var inputSafetyOffset: Int { get throws }
```
