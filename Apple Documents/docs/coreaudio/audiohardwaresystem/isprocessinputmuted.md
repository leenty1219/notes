---
title: "isProcessInputMuted"
path: /documentation/coreaudio/audiohardwaresystem/isprocessinputmuted
url: https://developer.apple.com/documentation/coreaudio/audiohardwaresystem/isprocessinputmuted
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# isProcessInputMuted

*Instance Property*

A Bool where true indicates that all data coming into the process for all devices will be silent. A value of false indicates that input data will be received normally.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var isProcessInputMuted: Bool { get throws }
```
