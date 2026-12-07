---
title: "translateTime(_:)"
path: /documentation/coreaudio/audiohardwaredevice/translatetime(_:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwaredevice/translatetime(_:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# translateTime(_:)

*Instance Method*

Translates the time in the device’s time base from one representation to another. Note that the device has to be running

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func translateTime(_ timestamp: AudioTimeStamp) throws -> AudioTimeStamp
```

## Parameters

- `timestamp`: An AudioTimeStamp containing the time to be translated.

## Return Value

An AudioTimeStamp containing the translated time.
