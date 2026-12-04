---
title: "isRunning"
path: /documentation/coreaudio/audiohardwareclock/isrunning
url: https://developer.apple.com/documentation/coreaudio/audiohardwareclock/isrunning
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# isRunning

*Instance Property*

A Bool where a value of false indicates the device is not providing timestamps and a value of true means that it is.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var isRunning: Bool { get throws }
```

## Discussion

The notification for this property is usually sent from the device’s IO thread.
