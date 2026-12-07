---
title: "CMSampleBuffer.SamplePropertiesCollection"
path: /documentation/coremedia/cmsamplebuffer/samplepropertiescollection
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/samplepropertiescollection
kind: struct
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CMSampleBuffer.SamplePropertiesCollection

*Structure*

Fixed size collection of sample information.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct SamplePropertiesCollection
```

## Overview

This collection contains one element for each sample in the sample buffer. The size of collection is fixed to the number of samples in a sample buffer. Convenience static methods are available on timings & sizes to create this collection by specifying just one value.

## Topics

### Initializers

- [`init()`](samplepropertiescollection/init().md) — Creates an empty collection.
- [`init(_:)`](samplepropertiescollection/init(__)~00a2b9.md)
- [`init(sampleCount:sizes:timings:attachments:)`](samplepropertiescollection/init(samplecount_sizes_timings_attachments_)~827a26.md) — Create a collection with specified sample information.

### Instance Properties

- [`attachments`](samplepropertiescollection/attachments.md) — Access sample attachments.
- [`count`](samplepropertiescollection/count.md) — The number of elements in the collection.
- [`endIndex`](samplepropertiescollection/endindex.md) — The position one greater than the last valid subscript argument.
- [`sizes`](samplepropertiescollection/sizes.md) — Access sample sizes.
- [`startIndex`](samplepropertiescollection/startindex.md) — The position of the first element.
- [`timings`](samplepropertiescollection/timings.md) — Access sample timings.

### Subscripts

- [`subscript(_:)`](samplepropertiescollection/subscript(__)~a99b68.md) — Accesses the element at the specified position.

## Relationships

### Conforms To

- [`BidirectionalCollection`](../../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`Collection`](../../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`ExpressibleByArrayLiteral`](../../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`MutableCollection`](../../swift/mutablecollection.md) — A collection that supports subscript assignment.
- [`RandomAccessCollection`](../../swift/randomaccesscollection.md) — A collection that supports efficient random-access index traversal.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../../swift/sequence.md) — A type that provides sequential, iterated access to its elements.
