---
title: "AVSpatialCaptureDiscomfortReason"
path: /documentation/avfoundation/avspatialcapturediscomfortreason
url: https://developer.apple.com/documentation/avfoundation/avspatialcapturediscomfortreason
kind: struct
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# AVSpatialCaptureDiscomfortReason

*Structure*

Constants that indicate the suitability of the current scene to create a comfortable viewing experience.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```swift
struct AVSpatialCaptureDiscomfortReason
```

## Topics

### Discomfort reasons

- [`notEnoughLight`](avspatialcapturediscomfortreason/notenoughlight.md) — A value that indicates the lighting of the current scene isn’t bright enough.
- [`subjectTooClose`](avspatialcapturediscomfortreason/subjecttooclose.md) — A value that indicates the focus point of the current scene is too close.

### Initializers

- [`init(rawValue:)`](avspatialcapturediscomfortreason/init(rawvalue_)~856649.md) — Creates a discomfort reason with a string value.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Supporting spatial capture

- [`spatialCaptureDiscomfortReasons`](avcapturedevice/spatialcapturediscomfortreasons.md) — Reasons why current environmental conditions aren’t suitable to capturing spatial videos that are comfortable to view.
