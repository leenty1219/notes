---
title: "connection(with:)"
path: /documentation/avfoundation/avcaptureoutput/connection(with:)
url: https://developer.apple.com/documentation/avfoundation/avcaptureoutput/connection(with:)
kind: method
module: AVFoundation
platforms: "iOS 5.0+, iPadOS 5.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+"
---

# connection(with:)

*Instance Method*

Returns the first connection with an input port of a specified media type.

**Availability:** iOS 5.0+, iPadOS 5.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+, visionOS 1.0+

```swift
func connection(with mediaType: AVMediaType) -> AVCaptureConnection?
```

## Parameters

- `mediaType`: A media type such as [`video`](../avmediatype/video.md) or [`audio`](../avmediatype/audio.md).

## Return Value

The first capture connection that has the specified media type, or `nil` if no connection for the media type exists.

## See Also

### Accessing connections

- [`connections`](connections.md) — The capture output object’s connections.
- [`AVCaptureOutput.DataDroppedReason`](datadroppedreason.md) — Constants that define reasons for why the system dropped a frame.
