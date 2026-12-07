---
title: "setSubdevices(_:)"
path: /documentation/coreaudio/audiohardwareaggregatedevice/setsubdevices(_:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwareaggregatedevice/setsubdevices(_:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# setSubdevices(_:)

*Instance Method*

Set the subdevices property.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func setSubdevices(_ devices: [AudioHardwareClock]) throws
```

## Parameters

- `devices`: An array of AudioHardwareClocks representing all the devices and clocks to include in the aggregate device.
