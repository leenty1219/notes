---
title: "destroyAggregateDevice(_:)"
path: /documentation/coreaudio/audiohardwaresystem/destroyaggregatedevice(_:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwaresystem/destroyaggregatedevice(_:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# destroyAggregateDevice(_:)

*Instance Method*

Destroys the aggregate device represented by the given AudioHardwareAggregateDevice.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func destroyAggregateDevice(_ device: AudioHardwareAggregateDevice) throws
```

## Parameters

- `device`: The AudioHardwareAggregateDevice to destroy.

## Discussion

The actual destruction of the aggregate device is asynchronous and may take place after the call to this routine has returned.
