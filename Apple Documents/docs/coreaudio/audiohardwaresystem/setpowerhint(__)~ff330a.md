---
title: "setPowerHint(_:)"
path: /documentation/coreaudio/audiohardwaresystem/setpowerhint(_:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwaresystem/setpowerhint(_:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# setPowerHint(_:)

*Instance Method*

Set the powerHint property.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func setPowerHint(_ hint: AudioHardwarePowerHint) throws
```

## Parameters

- `hint`: An AudioHardwarePowerHint enum indicating how aggressive the system can be with optimizations that save power.
