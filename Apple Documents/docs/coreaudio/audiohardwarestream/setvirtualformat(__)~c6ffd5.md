---
title: "setVirtualFormat(_:)"
path: /documentation/coreaudio/audiohardwarestream/setvirtualformat(_:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwarestream/setvirtualformat(_:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# setVirtualFormat(_:)

*Instance Method*

Set the virtualFormat property.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func setVirtualFormat(_ format: AudioStreamBasicDescription) throws
```

## Parameters

- `format`: An AudioStreamBasicDescription that describes the data format in which all IOProcs for the owning device will perform IO transactions.
