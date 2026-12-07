---
title: "availableVirtualFormats"
path: /documentation/coreaudio/audiohardwarestream/availablevirtualformats
url: https://developer.apple.com/documentation/coreaudio/audiohardwarestream/availablevirtualformats
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# availableVirtualFormats

*Instance Property*

An array of AudioStreamRangedDescriptions that describe the available data formats for the stream. The virtual format refers to the data format in which all IOProcs for the owning device will perform IO transactions.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var availableVirtualFormats: [AudioStreamRangedDescription] { get throws }
```
