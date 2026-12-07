---
title: "uid"
path: /documentation/coreaudio/audiohardwareclock/uid
url: https://developer.apple.com/documentation/coreaudio/audiohardwareclock/uid
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# uid

*Instance Property*

A String that contains a persistent identifier for the clock device. A clock’s UID is persistent across boots. The content of the UID string is a black box and may contain information that is unique to a particular instance of an clock’s hardware or unique to the CPU. Therefore they are not suitable for passing between CPUs or for identifying similar models of hardware.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var uid: String { get throws }
```
