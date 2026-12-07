---
title: "streams"
path: /documentation/coreaudio/audiohardwaredevice/streams
url: https://developer.apple.com/documentation/coreaudio/audiohardwaredevice/streams
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# streams

*Instance Property*

An array of AudioHardwareStreams that represent the IO streams of the device.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var streams: [AudioHardwareStream] { get throws }
```

## Discussion

If a notification is received for this property, any cached stream objects for the device become invalid and need to be re-fetched.
