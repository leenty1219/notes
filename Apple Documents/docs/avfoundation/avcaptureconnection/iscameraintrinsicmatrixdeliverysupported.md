---
title: "isCameraIntrinsicMatrixDeliverySupported"
path: /documentation/avfoundation/avcaptureconnection/iscameraintrinsicmatrixdeliverysupported
url: https://developer.apple.com/documentation/avfoundation/avcaptureconnection/iscameraintrinsicmatrixdeliverysupported
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# isCameraIntrinsicMatrixDeliverySupported

*Instance Property*

A Boolean value that indicates whether the capture connection currently supports delivering camera intrinsics information.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var isCameraIntrinsicMatrixDeliverySupported: Bool { get }
```

## Discussion

A value of [`true`](../../swift/true.md) means you can set [`isCameraIntrinsicMatrixDeliveryEnabled`](iscameraintrinsicmatrixdeliveryenabled.md) to [`true`](../../swift/true.md). The property is only [`true`](../../swift/true.md) if both the connection’s input device format and output type support delivering camera intrinsics. In iOS 11, the [`AVCaptureVideoDataOutput`](../avcapturevideodataoutput.md) class is the only output type that supports camera intrinsics.

## See Also

### Delivering camera calibration settings

- [`isCameraIntrinsicMatrixDeliveryEnabled`](iscameraintrinsicmatrixdeliveryenabled.md) — A Boolean value that indicates whether the connection can configure the capture pipeline to deliver camera intrinsics information.
