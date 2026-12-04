---
title: "HKAppleECGAlgorithmVersion"
path: /documentation/healthkit/hkappleecgalgorithmversion
url: https://developer.apple.com/documentation/healthkit/hkappleecgalgorithmversion
kind: enum
module: HealthKit
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+"
---

# HKAppleECGAlgorithmVersion

*Enumeration*

Version numbers for the algorithm Apple Watch uses to generate an ECG reading.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 13.0+, visionOS 1.0+, watchOS 7.0+

```swift
enum HKAppleECGAlgorithmVersion
```

## Topics

### Versions

- [`HKAppleECGAlgorithmVersion.version1`](hkappleecgalgorithmversion/version1.md) — The version 1 algorithm.
- [`HKAppleECGAlgorithmVersion.version2`](hkappleecgalgorithmversion/version2.md) — The version 2 algorithm.

### Initializers

- [`init(rawValue:)`](hkappleecgalgorithmversion/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Specifying Metadata

- [`HKMetadataKeyAppleECGAlgorithmVersion`](hkmetadatakeyappleecgalgorithmversion.md) — A key for metadata indicating the version number of the algorithm Apple Watch uses to generate an ECG reading.
