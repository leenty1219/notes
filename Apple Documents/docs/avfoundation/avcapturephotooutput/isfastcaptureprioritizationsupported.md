---
title: "isFastCapturePrioritizationSupported"
path: /documentation/avfoundation/avcapturephotooutput/isfastcaptureprioritizationsupported
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/isfastcaptureprioritizationsupported
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# isFastCapturePrioritizationSupported

*Instance Property*

A Boolean value that indicates whether the photo output supports fast capture prioritization.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
var isFastCapturePrioritizationSupported: Bool { get set }
```

## See Also

### Managing responsive capture

- [`captureReadiness`](capturereadiness-swift.property.md) — A value that specifies whether the photo output is ready to respond to new capture requests in a timely manner.
- [`AVCapturePhotoOutput.CaptureReadiness`](capturereadiness-swift.enum.md) — Constants that indicate whether the output is ready to receive capture requests.
- [`isAutoDeferredPhotoDeliveryEnabled`](isautodeferredphotodeliveryenabled.md) — A Boolean value that indicates the enabled state of automatic deferred photo delivery.
- [`isAutoDeferredPhotoDeliverySupported`](isautodeferredphotodeliverysupported.md) — A Boolean value that indicates whether the photo output supports deferred photo delivery.
- [`isFastCapturePrioritizationEnabled`](isfastcaptureprioritizationenabled.md) — A Boolean value that indicates whether the output enables fast capture prioritization.
- [`isResponsiveCaptureSupported`](isresponsivecapturesupported.md) — A Boolean value that indicates whether the photo output supports responsive capture.
- [`isResponsiveCaptureEnabled`](isresponsivecaptureenabled.md) — A Boolean value that indicates whether the photo output configuration enables responsive capture.
- [`isZeroShutterLagSupported`](iszeroshutterlagsupported.md) — A Boolean value that indicates whether the photo output supports zero shutter lag.
- [`isZeroShutterLagEnabled`](iszeroshutterlagenabled.md) — A Boolean value that indicates whether the photo output configuration enables zero shutter lag.
