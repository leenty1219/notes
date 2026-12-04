---
title: "unload()"
path: /documentation/coreaudio/audiohardwaresystem/unload()
url: https://developer.apple.com/documentation/coreaudio/audiohardwaresystem/unload()
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# unload()

*Instance Method*

Terminates all IO on all devices within the process and releases all resources capable of being released. This essentially returns the HAL to its uninitialized state.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func unload() throws
```
