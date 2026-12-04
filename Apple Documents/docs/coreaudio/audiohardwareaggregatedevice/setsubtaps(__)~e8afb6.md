---
title: "setSubtaps(_:)"
path: /documentation/coreaudio/audiohardwareaggregatedevice/setsubtaps(_:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwareaggregatedevice/setsubtaps(_:)
kind: method
module: Core Audio
platforms: "macOS 15.0+"
---

# setSubtaps(_:)

*Instance Method*

Set the subtaps property.

**Availability:** macOS 15.0+

```swift
func setSubtaps(_ taps: [AudioHardwareTap]) throws
```

## Parameters

- `taps`: An array of AudioHardwareTaps representing all the taps to include in the aggregate device.
