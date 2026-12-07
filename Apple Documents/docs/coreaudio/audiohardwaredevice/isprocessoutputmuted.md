---
title: "isProcessOutputMuted"
path: /documentation/coreaudio/audiohardwaredevice/isprocessoutputmuted
url: https://developer.apple.com/documentation/coreaudio/audiohardwaredevice/isprocessoutputmuted
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# isProcessOutputMuted

*Instance Property*

A Bool where true indicates that the current process’s output audio will be zeroed out by the system.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var isProcessOutputMuted: Bool { get throws }
```

## Discussion

This property does not apply to aggregate devices, just real, physical devices.
