---
title: "isAutoDeferredPhotoDeliveryEnabled"
path: /documentation/avfoundation/avcapturephotooutput/isautodeferredphotodeliveryenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/isautodeferredphotodeliveryenabled
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+"
---

# isAutoDeferredPhotoDeliveryEnabled

*Instance Property*

A Boolean value that indicates the enabled state of automatic deferred photo delivery.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+

```swift
var isAutoDeferredPhotoDeliveryEnabled: Bool { get set }
```

## Discussion

Changing this value requires a lengthy reconfiguration of the capture pipeline, so you should set this property before calling [`startRunning()`](../avcapturesession/startrunning().md) on the capture session.

Setting this property to [`true`](../../swift/true.md) throws an invalid argument exception the value of [`isAutoDeferredPhotoDeliverySupported`](isautodeferredphotodeliverysupported.md) is [`false`](../../swift/false.md).

## See Also

### Managing responsive capture

- [`captureReadiness`](capturereadiness-swift.property.md) — A value that specifies whether the photo output is ready to respond to new capture requests in a timely manner.
- [`AVCapturePhotoOutput.CaptureReadiness`](capturereadiness-swift.enum.md) — Constants that indicate whether the output is ready to receive capture requests.
- [`isAutoDeferredPhotoDeliverySupported`](isautodeferredphotodeliverysupported.md) — A Boolean value that indicates whether the photo output supports deferred photo delivery.
- [`isFastCapturePrioritizationSupported`](isfastcaptureprioritizationsupported.md) — A Boolean value that indicates whether the photo output supports fast capture prioritization.
- [`isFastCapturePrioritizationEnabled`](isfastcaptureprioritizationenabled.md) — A Boolean value that indicates whether the output enables fast capture prioritization.
- [`isResponsiveCaptureSupported`](isresponsivecapturesupported.md) — A Boolean value that indicates whether the photo output supports responsive capture.
- [`isResponsiveCaptureEnabled`](isresponsivecaptureenabled.md) — A Boolean value that indicates whether the photo output configuration enables responsive capture.
- [`isZeroShutterLagSupported`](iszeroshutterlagsupported.md) — A Boolean value that indicates whether the photo output supports zero shutter lag.
- [`isZeroShutterLagEnabled`](iszeroshutterlagenabled.md) — A Boolean value that indicates whether the photo output configuration enables zero shutter lag.
