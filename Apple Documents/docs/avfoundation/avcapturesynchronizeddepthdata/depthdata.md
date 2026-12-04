---
title: "depthData"
path: /documentation/avfoundation/avcapturesynchronizeddepthdata/depthdata
url: https://developer.apple.com/documentation/avfoundation/avcapturesynchronizeddepthdata/depthdata
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# depthData

*Instance Property*

The depth data captured at this synchronization point.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var depthData: AVDepthData { get }
```

## Discussion

If the [`depthDataWasDropped`](depthdatawasdropped.md) property is [`true`](../../swift/true.md), this [`AVDepthData`](../avdepthdata.md) object does not contain a depth map (instead, it contains only metadata).

This value is equivalent to that provided by the [`depthDataOutput(_:didOutput:timestamp:connection:)`](../avcapturedepthdataoutputdelegate/depthdataoutput(__didoutput_timestamp_connection_)~0d9298.md) or [`depthDataOutput(_:didDrop:timestamp:connection:reason:)`](../avcapturedepthdataoutputdelegate/depthdataoutput(__diddrop_timestamp_connection_reason_)~666b7f.md) delegate method when using a depth capture output without a data output synchronizer.
