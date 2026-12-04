---
title: "timestamp"
path: /documentation/avfoundation/avcapturesynchronizeddata/timestamp
url: https://developer.apple.com/documentation/avfoundation/avcapturesynchronizeddata/timestamp
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# timestamp

*Instance Property*

The time at which this synchronized data was captured.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var timestamp: CMTime { get }
```

## Discussion

Synchronized data is always synchronized to the [`masterClock`](../avcapturesession/masterclock.md) time of the [`AVCaptureSession`](../avcapturesession.md) object to which the data output is connected.
