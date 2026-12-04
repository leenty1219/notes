---
title: "CMMutableDataBlockBuffer.MemoryPool"
path: /documentation/coremedia/cmmutabledatablockbuffer/memorypool
url: https://developer.apple.com/documentation/coremedia/cmmutabledatablockbuffer/memorypool
kind: class
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CMMutableDataBlockBuffer.MemoryPool

*Class*

Optimize memory allocations when working with large block buffers.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
final class MemoryPool
```

## Overview

This is a memory allocation service that holds a pool of recently deallocated memory. Its purpose is to speed up subsequent allocations of the same size. You should use a pool in cases where you need to repeatedly allocate large blocks of memory, such as a video encoding app that outputs compressed data.

This object allocates memory by page. It doesn’t sub-allocate memory within pages, so don’t use it to allocate small blocks. A pool instance deallocates memory if it isn’t reused in `ageOutDuration`, so that short-term peak usage doesn’t cause persistent bloat.

## Topics

### Initializers

- [`init(ageOutDuration:)`](memorypool/init(ageoutduration_)~62b4a3.md)

### Instance Methods

- [`flush()`](memorypool/flush().md) — Release all memory that the pool was waiting to deallocate.
- [`makeBlockBuffer(copying:)`](memorypool/makeblockbuffer(copying_)~d56cd9.md) — Creates a block buffer by copying the given audio buffer list.
- [`makeBlockBuffer(count:)`](memorypool/makeblockbuffer(count_)~c11b62.md) — Creates a block buffer with `count` number of bytes.

## Relationships

### Conforms To

- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
