---
title: "setPhysicalFormat(_:)"
path: /documentation/coreaudio/audiohardwarestream/setphysicalformat(_:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwarestream/setphysicalformat(_:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# setPhysicalFormat(_:)

*Instance Method*

Set the physicalFormat property.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func setPhysicalFormat(_ format: AudioStreamBasicDescription) throws
```

## Parameters

- `format`: An AudioStreamBasicDescription that describes the data format in which the hardware for the owning device will perform IO transactions.
