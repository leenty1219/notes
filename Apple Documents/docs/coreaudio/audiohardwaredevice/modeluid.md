---
title: "modelUID"
path: /documentation/coreaudio/audiohardwaredevice/modeluid
url: https://developer.apple.com/documentation/coreaudio/audiohardwaredevice/modeluid
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# modelUID

*Instance Property*

A String that contains a persistent identifier for the model of a device. The identifier is unique such that the identifier from two devices are equal if and only if the two devices are the exact same model from the same manufacturer. Further, the identifier has to be the same no matter on what machine the device appears.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var modelUID: String { get throws }
```
