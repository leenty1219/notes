---
title: "timestamp"
path: /documentation/avfoundation/avcapturephoto/timestamp
url: https://developer.apple.com/documentation/avfoundation/avcapturephoto/timestamp
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# timestamp

*Instance Property*

The time at which the image was captured.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
var timestamp: CMTime { get }
```

## Discussion

This timestamp is always synchronized to the [`masterClock`](../avcapturesession/masterclock.md) time of the [`AVCaptureSession`](../avcapturesession.md) object to which the photo output is connected.

## See Also

### Resolving photo capture requests

- [`resolvedSettings`](resolvedsettings.md) — The settings object that was used to request this photo capture.
- [`photoCount`](photocount.md) — The 1-based index of this photo capture relative to other results from the same capture request.
