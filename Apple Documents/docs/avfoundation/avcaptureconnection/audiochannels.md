---
title: "audioChannels"
path: /documentation/avfoundation/avcaptureconnection/audiochannels
url: https://developer.apple.com/documentation/avfoundation/avcaptureconnection/audiochannels
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# audioChannels

*Instance Property*

An array of audio channels that the connection provides.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var audioChannels: [AVCaptureAudioChannel] { get }
```

## Discussion

The property only applies to a video connection.

## See Also

### Inspecting a connection

- [`inputPorts`](inputports.md) — An array of the connection’s input ports.
- [`output`](output.md) — The connection’s output port, if applicable.
- [`videoPreviewLayer`](videopreviewlayer.md) — The video preview layer associated with the connection.
