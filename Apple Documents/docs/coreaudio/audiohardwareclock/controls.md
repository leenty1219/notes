---
title: "controls"
path: /documentation/coreaudio/audiohardwareclock/controls
url: https://developer.apple.com/documentation/coreaudio/audiohardwareclock/controls
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# controls

*Instance Property*

An array of AudioHardwareControls that represent the controls of the device.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var controls: [AudioHardwareControl] { get throws }
```

## Discussion

If a notification is received for kAudioClockDevicePropertyControlList or kAudioObjectPropertyControlList, any cached AudioHardwareControl objects become invalid and need to be re-fetched.
