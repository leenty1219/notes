---
title: "CMSampleBuffer.SampleProperties"
path: /documentation/coremedia/cmsamplebuffer/sampleproperties
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/sampleproperties
kind: struct
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CMSampleBuffer.SampleProperties

*Structure*

Information about a sample in the sample buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct SampleProperties
```

## Overview

Each sample buffer holds a [`CMSampleBuffer.SamplePropertiesCollection`](samplepropertiescollection.md) which provides this sample information for each sample in the sample buffer.

## Topics

### Initializers

- [`init(size:timing:attachments:)`](sampleproperties/init(size_timing_attachments_)~dfa14d.md)

### Instance Properties

- [`attachments`](sampleproperties/attachments.md) — Attachments of the sample.
- [`size`](sampleproperties/size.md) — Size in bytes of the sample.
- [`timing`](sampleproperties/timing.md) — Timing information of the sample.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
