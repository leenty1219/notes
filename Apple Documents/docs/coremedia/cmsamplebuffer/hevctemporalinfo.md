---
title: "CMSampleBuffer.HEVCTemporalInfo"
path: /documentation/coremedia/cmsamplebuffer/hevctemporalinfo
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/hevctemporalinfo
kind: struct
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CMSampleBuffer.HEVCTemporalInfo

*Structure*

The temporal layer information for all samples in a temporal layer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct HEVCTemporalInfo
```

## Overview

The members of this struct represents the `tscl` sample group as defined in ISO/IEC 14496‐15 section 8.4.5 Temporal scalability sample grouping..

## Topics

### Initializers

- [`init(temporalLayerID:profileSpace:tierFlag:profileIndex:profileCompatibilityFlags:constraintIndicatorFlags:levelIndex:)`](hevctemporalinfo/init(temporallayerid_profilespace_tierflag_profileindex_profilecompatibilityflags_constraintindicatorflags_levelindex_)~f6ecdf.md)

### Instance Properties

- [`constraintIndicatorFlags`](hevctemporalinfo/constraintindicatorflags.md)
- [`levelIndex`](hevctemporalinfo/levelindex.md)
- [`profileCompatibilityFlags`](hevctemporalinfo/profilecompatibilityflags.md)
- [`profileIndex`](hevctemporalinfo/profileindex.md)
- [`profileSpace`](hevctemporalinfo/profilespace.md)
- [`temporalLayerID`](hevctemporalinfo/temporallayerid.md)
- [`tierFlag`](hevctemporalinfo/tierflag.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
