---
title: "processes"
path: /documentation/coreaudio/audiohardwaresystem/processes
url: https://developer.apple.com/documentation/coreaudio/audiohardwaresystem/processes
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# processes

*Instance Property*

An array of AudioHardwareProcesses that represent the Process objects for all client processes currently connected to the system.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var processes: [AudioHardwareProcess] { get throws }
```
