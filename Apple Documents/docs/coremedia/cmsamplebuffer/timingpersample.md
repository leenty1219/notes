---
title: "CMSampleBuffer.TimingPerSample"
path: /documentation/coremedia/cmsamplebuffer/timingpersample
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/timingpersample
kind: enum
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CMSampleBuffer.TimingPerSample

*Enumeration*

Specifies timing of each sample in a sample buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum TimingPerSample
```

## Topics

### Enumeration Cases

- [`CMSampleBuffer.TimingPerSample.distinct(_:)`](timingpersample/distinct(__)~4783a9.md) — Each sample has distinct timing.
- [`CMSampleBuffer.TimingPerSample.sequential(startingAt:)`](timingpersample/sequential(startingat_)~d983e3.md) — All samples are adjacent to each other and have the same duration.

### Type Methods

- [`sequential(presentationTimeOfFirstSample:uniformDuration:decodeTimeOfFirstSample:)`](timingpersample/sequential(presentationtimeoffirstsample_uniformduration_decodetimeoffirstsample_)~507c4d.md) — All samples are adjacent to each other and have the same duration.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
