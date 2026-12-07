---
title: "availablePhysicalFormats"
path: /documentation/coreaudio/audiohardwarestream/availablephysicalformats
url: https://developer.apple.com/documentation/coreaudio/audiohardwarestream/availablephysicalformats
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# availablePhysicalFormats

*Instance Property*

An array of AudioStreamRangedDescriptions that describe the available data formats for the stream. The physical format refers to the data format in which the hardware for the owning device performs its IO transactions.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var availablePhysicalFormats: [AudioStreamRangedDescription] { get throws }
```
