---
title: "CMSampleBuffer.Content"
path: /documentation/coremedia/cmsamplebuffer/content
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/content
kind: protocol
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CMSampleBuffer.Content

*Protocol*

All buffer types that can be carried by sample buffer are marked by this protocol.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
protocol Content : Sendable
```

## Overview

Note: This protocol is a marker protocol sealed to CoreMedia framework. Any types outside of the CoreMedia framework that implement this protocol will cause precondition failures when passed to sample buffer methods.

## Relationships

### Inherits From

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Inherited By

- [`CMSampleBuffer.ContentWithFormatDescription`](contentwithformatdescription.md) — This is a marker protocol to indicate content that always has a format description.
- [`CMSampleBuffer.MultiSampleContent`](multisamplecontent.md) — This is a marker protocol to indicate content that supports multiple samples.

### Conforming Types

- [`CMReadOnlyDataBlockBuffer`](../cmreadonlydatablockbuffer.md) — A block buffer that provides read-only access to the a range of bytes.
- [`CMSampleBuffer.DynamicContent`](dynamiccontent.md) — Sample buffer content not known at compile time.
- [`CMSampleDataReference`](../cmsampledatareference.md) — References sample data in at a URL.
