---
title: "CVPixelBufferPool"
path: /documentation/corevideo/cvpixelbufferpool
url: https://developer.apple.com/documentation/corevideo/cvpixelbufferpool
kind: class
module: Core Video
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+"
---

# CVPixelBufferPool

*Class*

A reference to a pixel buffer pool object.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.0+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+, watchOS 4.0+

```swift
class CVPixelBufferPool
```

## Overview

CVPixelBufferPool is a utility object for managing a recyclable set of [`CVPixelBuffer`](cvpixelbuffer.md) objects.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Data types

- [`CVPixelBufferPoolFlushFlags`](cvpixelbufferpoolflushflags.md) — The flags to pass to flush the pool.
