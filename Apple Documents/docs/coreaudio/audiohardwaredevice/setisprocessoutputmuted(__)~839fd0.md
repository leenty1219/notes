---
title: "setIsProcessOutputMuted(_:)"
path: /documentation/coreaudio/audiohardwaredevice/setisprocessoutputmuted(_:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwaredevice/setisprocessoutputmuted(_:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# setIsProcessOutputMuted(_:)

*Instance Method*

Set the isProcessOutputMuted property.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func setIsProcessOutputMuted(_ muted: Bool) throws
```

## Parameters

- `muted`: A Bool where true indicates that the current process’s audio will be zeroed out by the system.

## Discussion

This property does not apply to aggregate devices, just real, physical devices.
