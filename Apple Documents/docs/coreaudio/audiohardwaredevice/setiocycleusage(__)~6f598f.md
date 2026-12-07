---
title: "setIOCycleUsage(_:)"
path: /documentation/coreaudio/audiohardwaredevice/setiocycleusage(_:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwaredevice/setiocycleusage(_:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# setIOCycleUsage(_:)

*Instance Method*

Set the ioCycleUsage property.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func setIOCycleUsage(_ usage: Float) throws
```

## Parameters

- `usage`: A Float whose range is from 0 to 1. This value indicates how much of the client portion of the IO cycle the process will use.
