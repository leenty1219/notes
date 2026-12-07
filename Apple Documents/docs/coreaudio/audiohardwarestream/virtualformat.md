---
title: "virtualFormat"
path: /documentation/coreaudio/audiohardwarestream/virtualformat
url: https://developer.apple.com/documentation/coreaudio/audiohardwarestream/virtualformat
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# virtualFormat

*Instance Property*

An AudioStreamBasicDescription that describes the current data format for the stream. The virtual format refers to the data format in which all IOProcs for the owning device will perform IO transactions.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var virtualFormat: AudioStreamBasicDescription { get throws }
```
