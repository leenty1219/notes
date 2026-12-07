---
title: "CMMutableDataBlockBuffer.BlockSource"
path: /documentation/coremedia/cmmutabledatablockbuffer/blocksource
url: https://developer.apple.com/documentation/coremedia/cmmutabledatablockbuffer/blocksource
kind: struct
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CMMutableDataBlockBuffer.BlockSource

*Structure*

Provides ability to allocate memory for blocks using custom allocator

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct BlockSource
```

## Topics

### Initializers

- [`init(allocate:deallocate:)`](blocksource/init(allocate_deallocate_)~ac5945.md)

### Instance Properties

- [`allocate`](blocksource/allocate.md)
- [`deallocate`](blocksource/deallocate.md)

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
