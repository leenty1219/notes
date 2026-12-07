---
title: "captureReadiness"
path: /documentation/avfoundation/avcapturephotooutputreadinesscoordinator/capturereadiness
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutputreadinesscoordinator/capturereadiness
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# captureReadiness

*Instance Property*

A value that indicates whether the coordinator’s photo output is ready to respond to new capture requests in a timely manner.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
var captureReadiness: AVCapturePhotoOutput.CaptureReadiness { get }
```

## Discussion

The value incorporates the photo output’s [`captureReadiness`](../avcapturephotooutput/capturereadiness-swift.property.md) property value and any requests registered by calling the [`startTrackingCaptureRequest(using:)`](starttrackingcapturerequest(using_)~c8d425.md) method. The system updates this value before calling the [`readinessCoordinator(_:captureReadinessDidChange:)`](../avcapturephotooutputreadinesscoordinatordelegate/readinesscoordinator(__capturereadinessdidchange_)~b25364.md) method.

This property is key-value observable.
