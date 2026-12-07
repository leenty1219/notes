---
title: "layerWithSession:"
path: /documentation/avfoundation/avcapturevideopreviewlayer/layerwithsession:
url: https://developer.apple.com/documentation/avfoundation/avcapturevideopreviewlayer/layerwithsession:
kind: method
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# layerWithSession:

*Type Method*

Returns a new layer to preview the visual output of a capture session.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```occ
+ (instancetype) layerWithSession:(AVCaptureSession *) session;
```

## Parameters

- `session`: The capture session from which to source the preview.

## Return Value

A preview layer.

## See Also

### Creating a preview layer

- [`init(session:)`](init(session_)~dd7b5b.md) — Creates a layer to preview the visual output of a capture session.
- [`layerWithSessionWithNoConnection:`](layerwithsessionwithnoconnection_~e75695.md) — Returns a new layer to preview the visual output of a capture session, without making connections to eligible video inputs.
- [`init(sessionWithNoConnection:)`](init(sessionwithnoconnection_)~fb697a.md) — Creates a layer to preview the visual output of a capture session, without making connections to eligible video inputs.
