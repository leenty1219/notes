---
title: "AVCapturePhotoOutput.CaptureReadiness"
path: /documentation/avfoundation/avcapturephotooutput/capturereadiness-swift.enum
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/capturereadiness-swift.enum
kind: enum
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# AVCapturePhotoOutput.CaptureReadiness

*Enumeration*

Constants that indicate whether the output is ready to receive capture requests.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
enum CaptureReadiness
```

## Topics

### Readiness states

- [`AVCapturePhotoOutput.CaptureReadiness.sessionNotRunning`](capturereadiness-swift.enum/sessionnotrunning.md) — Indicates that the session isn’t running and the output isn’t ready to receive requests.
- [`AVCapturePhotoOutput.CaptureReadiness.notReadyMomentarily`](capturereadiness-swift.enum/notreadymomentarily.md) — Indicates that the output isn’t ready to receive requests, but may be ready shortly.
- [`AVCapturePhotoOutput.CaptureReadiness.notReadyWaitingForCapture`](capturereadiness-swift.enum/notreadywaitingforcapture.md) — Indicates that the output isn’t ready to receive requests for a longer duration because it’s busy capturing.
- [`AVCapturePhotoOutput.CaptureReadiness.notReadyWaitingForProcessing`](capturereadiness-swift.enum/notreadywaitingforprocessing.md) — Indicates that the output isn’t ready to receive requests for a longer duration because it’s busy processing.
- [`AVCapturePhotoOutput.CaptureReadiness.ready`](capturereadiness-swift.enum/ready.md) — Indicates that the output is ready to receive new requests.

### Initializers

- [`init(rawValue:)`](capturereadiness-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Managing responsive capture

- [`captureReadiness`](capturereadiness-swift.property.md) — A value that specifies whether the photo output is ready to respond to new capture requests in a timely manner.
- [`isAutoDeferredPhotoDeliveryEnabled`](isautodeferredphotodeliveryenabled.md) — A Boolean value that indicates the enabled state of automatic deferred photo delivery.
- [`isAutoDeferredPhotoDeliverySupported`](isautodeferredphotodeliverysupported.md) — A Boolean value that indicates whether the photo output supports deferred photo delivery.
- [`isFastCapturePrioritizationSupported`](isfastcaptureprioritizationsupported.md) — A Boolean value that indicates whether the photo output supports fast capture prioritization.
- [`isFastCapturePrioritizationEnabled`](isfastcaptureprioritizationenabled.md) — A Boolean value that indicates whether the output enables fast capture prioritization.
- [`isResponsiveCaptureSupported`](isresponsivecapturesupported.md) — A Boolean value that indicates whether the photo output supports responsive capture.
- [`isResponsiveCaptureEnabled`](isresponsivecaptureenabled.md) — A Boolean value that indicates whether the photo output configuration enables responsive capture.
- [`isZeroShutterLagSupported`](iszeroshutterlagsupported.md) — A Boolean value that indicates whether the photo output supports zero shutter lag.
- [`isZeroShutterLagEnabled`](iszeroshutterlagenabled.md) — A Boolean value that indicates whether the photo output configuration enables zero shutter lag.
