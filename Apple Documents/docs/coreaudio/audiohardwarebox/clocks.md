---
title: "clocks"
path: /documentation/coreaudio/audiohardwarebox/clocks
url: https://developer.apple.com/documentation/coreaudio/audiohardwarebox/clocks
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# clocks

*Instance Property*

An array of AudioHardwareClocks that represent all the clock objects that came out of the given box. Note that until a box is enabled, this list will be empty.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var clocks: [AudioHardwareClock] { get throws }
```
