---
title: "layerWithSessionWithNoConnection:"
path: /documentation/avfoundation/avcapturevideopreviewlayer/layerwithsessionwithnoconnection:
url: https://developer.apple.com/documentation/avfoundation/avcapturevideopreviewlayer/layerwithsessionwithnoconnection:
kind: method
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# layerWithSessionWithNoConnection:

*Type Method*

Returns a new layer to preview the visual output of a capture session, without making connections to eligible video inputs.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```occ
+ (instancetype) layerWithSessionWithNoConnection:(AVCaptureSession *) session;
```

## Parameters

- `session`: A capture session to preview.

## Return Value

A preview layer with no connections to a session’s eligible video inputs

## Discussion

Only use this initializer if you intend to manually connect the layer to a particular [`AVCaptureInput.Port`](../avcaptureinput/port.md) by calling the session’s [`addConnection(_:)`](../avcapturesession/addconnection(__)~583365.md) method.

## See Also

### Creating a preview layer

- [`layerWithSession:`](layerwithsession_~e6aafc.md) — Returns a new layer to preview the visual output of a capture session.
- [`init(session:)`](init(session_)~dd7b5b.md) — Creates a layer to preview the visual output of a capture session.
- [`init(sessionWithNoConnection:)`](init(sessionwithnoconnection_)~fb697a.md) — Creates a layer to preview the visual output of a capture session, without making connections to eligible video inputs.
