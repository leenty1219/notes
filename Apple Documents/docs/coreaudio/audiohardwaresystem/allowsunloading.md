---
title: "allowsUnloading"
path: /documentation/coreaudio/audiohardwaresystem/allowsunloading
url: https://developer.apple.com/documentation/coreaudio/audiohardwaresystem/allowsunloading
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# allowsUnloading

*Instance Property*

A Bool where true indicates that this process wants the HAL to unload itself after a period of inactivity where there are no IOProcs and no listeners registered with any object.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var allowsUnloading: Bool { get throws }
```
