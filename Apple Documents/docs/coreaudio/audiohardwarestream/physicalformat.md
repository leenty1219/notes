---
title: "physicalFormat"
path: /documentation/coreaudio/audiohardwarestream/physicalformat
url: https://developer.apple.com/documentation/coreaudio/audiohardwarestream/physicalformat
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# physicalFormat

*Instance Property*

An AudioStreamBasicDescription that describes the current data format for the stream. The physical format refers to the data format in which the hardware for the owning device performs its IO transactions.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var physicalFormat: AudioStreamBasicDescription { get throws }
```
