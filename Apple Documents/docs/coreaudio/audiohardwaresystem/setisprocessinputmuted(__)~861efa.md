---
title: "setIsProcessInputMuted(_:)"
path: /documentation/coreaudio/audiohardwaresystem/setisprocessinputmuted(_:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwaresystem/setisprocessinputmuted(_:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# setIsProcessInputMuted(_:)

*Instance Method*

Set the isProcessInputMuted property.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func setIsProcessInputMuted(_ muted: Bool) throws
```

## Parameters

- `muted`: A Bool where true indicates that all data coming into the process for all devices will be silent.
