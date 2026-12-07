---
title: "CMSampleBuffer.SizePerSample"
path: /documentation/coremedia/cmsamplebuffer/sizepersample
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/sizepersample
kind: enum
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CMSampleBuffer.SizePerSample

*Enumeration*

Specifies size of each sample in a sample buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
enum SizePerSample
```

## Topics

### Enumeration Cases

- [`CMSampleBuffer.SizePerSample.distinct(_:)`](sizepersample/distinct(__)~4783a9.md) — Each sample has a distinct size.
- [`CMSampleBuffer.SizePerSample.uniform(_:)`](sizepersample/uniform(__)~64237c.md) — Each sample has the same size.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
