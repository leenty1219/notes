---
title: "isRunning"
path: /documentation/coreaudio/audiohardwareprocess/isrunning
url: https://developer.apple.com/documentation/coreaudio/audiohardwareprocess/isrunning
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# isRunning

*Instance Property*

A Bool where a value of true indicates that there is audio IO in progress in the process.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var isRunning: Bool { get throws }
```

## Discussion

Note that audio IO may be in progress even if no input or output streams are active.
