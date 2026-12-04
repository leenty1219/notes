---
title: "setSessionWithNoConnection(_:)"
path: /documentation/avfoundation/avcapturevideopreviewlayer/setsessionwithnoconnection(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturevideopreviewlayer/setsessionwithnoconnection(_:)
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# setSessionWithNoConnection(_:)

*Instance Method*

Associates a session with the layer without automatically forming a connection to an eligible input port.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
func setSessionWithNoConnection(_ session: AVCaptureSession)
```

## Parameters

- `session`: A capture session.

## Discussion

Only use this method if you intend to manually create a connection between the layer and a particular [`AVCaptureInput.Port`](../avcaptureinput/port.md), and add it to the session using its [`addConnection(_:)`](../avcapturesession/addconnection(__)~583365.md) method.

## See Also

### Session configuration

- [`session`](session.md) — A capture session with visual output to preview.
- [`connection`](connection.md) — An object that describes the connection from the layer to a particular input port.
