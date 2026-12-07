---
title: "session"
path: /documentation/avfoundation/avcapturevideopreviewlayer/session
url: https://developer.apple.com/documentation/avfoundation/avcapturevideopreviewlayer/session
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# session

*Instance Property*

A capture session with visual output to preview.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var session: AVCaptureSession? { get set }
```

## Mentioned in

- [Setting up a capture session](../setting-up-a-capture-session.md)

## See Also

### Session configuration

- [`connection`](connection.md) — An object that describes the connection from the layer to a particular input port.
- [`setSessionWithNoConnection(_:)`](setsessionwithnoconnection(__)~a8b460.md) — Associates a session with the layer without automatically forming a connection to an eligible input port.
