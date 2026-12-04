---
title: "isVideoStabilizationSupported"
path: /documentation/avfoundation/avcaptureconnection/isvideostabilizationsupported
url: https://developer.apple.com/documentation/avfoundation/avcaptureconnection/isvideostabilizationsupported
kind: property
module: AVFoundation
platforms: "iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isVideoStabilizationSupported

*Instance Property*

A Boolean value that indicates whether this connection supports video stabilization.

**Availability:** iOS 6.0+, iPadOS 6.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isVideoStabilizationSupported: Bool { get }
```

## Discussion

The connection only supports video stabilization for video connection types, but may not be available for all resolutions.

## See Also

### Stabilizing video

- [`activeVideoStabilizationMode`](activevideostabilizationmode.md) — The connection’s current stabilization mode.
- [`preferredVideoStabilizationMode`](preferredvideostabilizationmode.md) — The stabilization mode that’s the most appropriate for a video connection.
