---
title: "microphone"
path: /documentation/avfoundation/avcapturedevice/devicetype-swift.struct/microphone
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/devicetype-swift.struct/microphone
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# microphone

*Type Property*

A microphone device type.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
static let microphone: AVCaptureDevice.DeviceType
```

## Discussion

In iOS and tvOS, the system only exposes one capture device of this type. The audio routing subsystem decides which physical microphone to use, be it a built-in microphone, a wired headset, or an external microphone. The microphone device’s [`localizedName`](../localizedname.md) changes as the audio subsystem switches to a different physical device.

## See Also

### Microphones

- [`builtInMicrophone`](builtinmicrophone.md) — A built-in microphone. *(deprecated)*
