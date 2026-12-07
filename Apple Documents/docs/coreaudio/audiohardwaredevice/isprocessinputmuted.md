---
title: "isProcessInputMuted"
path: /documentation/coreaudio/audiohardwaredevice/isprocessinputmuted
url: https://developer.apple.com/documentation/coreaudio/audiohardwaredevice/isprocessinputmuted
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# isProcessInputMuted

*Instance Property*

A Bool where true indicates that the current process’s input audio will be zeroed out by the system.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var isProcessInputMuted: Bool { get throws }
```

## Discussion

This property does not apply to aggregate devices, just real, physical devices.
