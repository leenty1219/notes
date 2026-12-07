---
title: "AVCapturePhotoOutput.QualityPrioritization"
path: /documentation/avfoundation/avcapturephotooutput/qualityprioritization
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/qualityprioritization
kind: enum
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 13.0+, tvOS 17.0+"
---

# AVCapturePhotoOutput.QualityPrioritization

*Enumeration*

Constants that indicate how to prioritize photo quality relative to capture speed.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 13.0+, tvOS 17.0+

```swift
enum QualityPrioritization
```

## Topics

### Specifying priority

- [`AVCapturePhotoOutput.QualityPrioritization.speed`](qualityprioritization/speed.md) — Speed of photo delivery is most important, even at the expense of quality.
- [`AVCapturePhotoOutput.QualityPrioritization.quality`](qualityprioritization/quality.md) — Photo quality is most important, even at the expense of shot-to-shot time.
- [`AVCapturePhotoOutput.QualityPrioritization.balanced`](qualityprioritization/balanced.md) — Priority is balanced between photo quality and speed of delivery.

### Initializers

- [`init(rawValue:)`](qualityprioritization/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Setting the capture prioritization

- [`maxPhotoQualityPrioritization`](maxphotoqualityprioritization.md) — The highest quality the photo output should prepare to deliver on a capture-by-capture basis.
