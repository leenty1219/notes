---
title: "composition"
path: /documentation/coreaudio/audiohardwareaggregatedevice/composition
url: https://developer.apple.com/documentation/coreaudio/audiohardwareaggregatedevice/composition
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# composition

*Instance Property*

A Dictionary that describes the composition of the aggregate device. The keys for this CFDicitionary are defined in the AudioAggregateDevice Constants section of AudioHardware.h

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var composition: [String : Any] { get throws }
```
