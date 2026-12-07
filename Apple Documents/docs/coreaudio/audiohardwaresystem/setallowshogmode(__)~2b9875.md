---
title: "setAllowsHogMode(_:)"
path: /documentation/coreaudio/audiohardwaresystem/setallowshogmode(_:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwaresystem/setallowshogmode(_:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# setAllowsHogMode(_:)

*Instance Method*

Set the allowsHogMode property.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func setAllowsHogMode(_ allowed: Bool) throws
```

## Parameters

- `allowed`: A Bool where true indicates that this process wants the HAL to automatically take hog mode on behalf of the process.
