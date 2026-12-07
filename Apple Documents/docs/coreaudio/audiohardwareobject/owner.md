---
title: "owner"
path: /documentation/coreaudio/audiohardwareobject/owner
url: https://developer.apple.com/documentation/coreaudio/audiohardwareobject/owner
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# owner

*Instance Property*

An AudioHardwareObject that identifies this object’s owner. Note that all AudioHardwareObject are owned by some other AudioHardwareObject. The only exception is the AudioSystemObject, for which the value of this property is nil.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var owner: AudioHardwareObject? { get throws }
```
