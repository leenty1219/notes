---
title: "init(sessionWithNoConnection:)"
path: /documentation/avfoundation/avcapturevideopreviewlayer/init(sessionwithnoconnection:)
url: https://developer.apple.com/documentation/avfoundation/avcapturevideopreviewlayer/init(sessionwithnoconnection:)
kind: init
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# init(sessionWithNoConnection:)

*Initializer*

Creates a layer to preview the visual output of a capture session, without making connections to eligible video inputs.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
init(sessionWithNoConnection session: AVCaptureSession)
```

## Parameters

- `session`: A capture session to preview.

## Discussion

Only use this initializer if you intend to manually connect the layer to a particular [`AVCaptureInput.Port`](../avcaptureinput/port.md) by calling the session’s [`addConnection(_:)`](../avcapturesession/addconnection(__)~583365.md) method.

## See Also

### Creating a preview layer

- [`init(session:)`](init(session_)~dd7b5b.md) — Creates a layer to preview the visual output of a capture session.
