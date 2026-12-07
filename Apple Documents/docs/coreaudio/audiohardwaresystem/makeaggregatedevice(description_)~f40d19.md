---
title: "makeAggregateDevice(description:)"
path: /documentation/coreaudio/audiohardwaresystem/makeaggregatedevice(description:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwaresystem/makeaggregatedevice(description:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# makeAggregateDevice(description:)

*Instance Method*

Creates a new aggregate device  using the provided description.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func makeAggregateDevice(description: [String : Any]) throws -> AudioHardwareAggregateDevice?
```

## Parameters

- `description`: The Dictionary that specifies how to build the aggregate device. The supported keys are described in the AudioAggregateDevice Constants section of AudioHardware.h.

## Return Value

An AudioHardwareAggregateDevice representing the newly created aggregate device.
