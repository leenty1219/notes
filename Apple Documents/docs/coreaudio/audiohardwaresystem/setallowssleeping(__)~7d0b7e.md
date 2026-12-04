---
title: "setAllowsSleeping(_:)"
path: /documentation/coreaudio/audiohardwaresystem/setallowssleeping(_:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwaresystem/setallowssleeping(_:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# setAllowsSleeping(_:)

*Instance Method*

Set the allowsSleeping property.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func setAllowsSleeping(_ allowed: Bool) throws
```

## Parameters

- `allowed`: A Bool where true indicates that the process will allow the CPU to idle sleep even if there is audio IO in progress.
