---
title: "inputPorts"
path: /documentation/avfoundation/avcaptureconnection/inputports
url: https://developer.apple.com/documentation/avfoundation/avcaptureconnection/inputports
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+"
---

# inputPorts

*Instance Property*

An array of the connection’s input ports.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 2.1+

```swift
var inputPorts: [AVCaptureInput.Port] { get }
```

## Discussion

Input ports are instances of [`AVCaptureInput.Port`](../avcaptureinput/port.md).

## See Also

### Inspecting a connection

- [`output`](output.md) — The connection’s output port, if applicable.
- [`videoPreviewLayer`](videopreviewlayer.md) — The video preview layer associated with the connection.
- [`audioChannels`](audiochannels.md) — An array of audio channels that the connection provides.
