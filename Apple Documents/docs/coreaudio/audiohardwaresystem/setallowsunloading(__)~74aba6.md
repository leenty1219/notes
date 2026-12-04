---
title: "setAllowsUnloading(_:)"
path: /documentation/coreaudio/audiohardwaresystem/setallowsunloading(_:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwaresystem/setallowsunloading(_:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# setAllowsUnloading(_:)

*Instance Method*

Set the allowsUnloading property.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func setAllowsUnloading(_ allowed: Bool) throws
```

## Parameters

- `allowed`: A Bool where true indicates that this process wants the HAL to unload itself after a period of inactivity where there are no IOProcs and no listeners registered with any object.
