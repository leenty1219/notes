---
title: "connections"
path: /documentation/avfoundation/avcaptureoutput/connections
url: https://developer.apple.com/documentation/avfoundation/avcaptureoutput/connections
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+"
---

# connections

*Instance Property*

The capture output object’s connections.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 14.0+, macOS 10.7+, tvOS 17.0+

```swift
var connections: [AVCaptureConnection] { get }
```

## Discussion

Each connection object in the array describes the mapping between the output and the capture input ports.

## See Also

### Accessing connections

- [`connection(with:)`](connection(with_)~df0c70.md) — Returns the first connection with an input port of a specified media type.
- [`AVCaptureOutput.DataDroppedReason`](datadroppedreason.md) — Constants that define reasons for why the system dropped a frame.
