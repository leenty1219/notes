---
title: "videoPreviewLayer"
path: /documentation/avfoundation/avcaptureconnection/videopreviewlayer
url: https://developer.apple.com/documentation/avfoundation/avcaptureconnection/videopreviewlayer
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# videoPreviewLayer

*Instance Property*

The video preview layer associated with the connection.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var videoPreviewLayer: AVCaptureVideoPreviewLayer? { get }
```

## Discussion

The connection sets the property in its [`init(inputPort:videoPreviewLayer:)`](init(inputport_videopreviewlayer_)~d15fc7.md) initializer.

## See Also

### Inspecting a connection

- [`inputPorts`](inputports.md) — An array of the connection’s input ports.
- [`output`](output.md) — The connection’s output port, if applicable.
- [`audioChannels`](audiochannels.md) — An array of audio channels that the connection provides.
