---
title: "modelName"
path: /documentation/coreaudio/audiohardwareobject/modelname
url: https://developer.apple.com/documentation/coreaudio/audiohardwareobject/modelname
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# modelName

*Instance Property*

A String that contains the human readable model name of the object. The model name differs from name in that two objects of the same model will have the same value for this property but may have different values for name.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var modelName: String { get throws }
```
