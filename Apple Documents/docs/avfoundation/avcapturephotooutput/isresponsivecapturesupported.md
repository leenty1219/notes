---
title: "isResponsiveCaptureSupported"
path: /documentation/avfoundation/avcapturephotooutput/isresponsivecapturesupported
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/isresponsivecapturesupported
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# isResponsiveCaptureSupported

*Instance Property*

A Boolean value that indicates whether the photo output supports responsive capture.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
var isResponsiveCaptureSupported: Bool { get }
```

## See Also

### Managing responsive capture

- [`captureReadiness`](capturereadiness-swift.property.md) — A value that specifies whether the photo output is ready to respond to new capture requests in a timely manner.
- [`AVCapturePhotoOutput.CaptureReadiness`](capturereadiness-swift.enum.md) — Constants that indicate whether the output is ready to receive capture requests.
- [`isAutoDeferredPhotoDeliveryEnabled`](isautodeferredphotodeliveryenabled.md) — A Boolean value that indicates the enabled state of automatic deferred photo delivery.
- [`isAutoDeferredPhotoDeliverySupported`](isautodeferredphotodeliverysupported.md) — A Boolean value that indicates whether the photo output supports deferred photo delivery.
- [`isFastCapturePrioritizationSupported`](isfastcaptureprioritizationsupported.md) — A Boolean value that indicates whether the photo output supports fast capture prioritization.
- [`isFastCapturePrioritizationEnabled`](isfastcaptureprioritizationenabled.md) — A Boolean value that indicates whether the output enables fast capture prioritization.
- [`isResponsiveCaptureEnabled`](isresponsivecaptureenabled.md) — A Boolean value that indicates whether the photo output configuration enables responsive capture.
- [`isZeroShutterLagSupported`](iszeroshutterlagsupported.md) — A Boolean value that indicates whether the photo output supports zero shutter lag.
- [`isZeroShutterLagEnabled`](iszeroshutterlagenabled.md) — A Boolean value that indicates whether the photo output configuration enables zero shutter lag.
