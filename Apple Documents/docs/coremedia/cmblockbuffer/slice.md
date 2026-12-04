---
title: "CMBlockBuffer.Slice"
path: /documentation/coremedia/cmblockbuffer/slice
url: https://developer.apple.com/documentation/coremedia/cmblockbuffer/slice
kind: struct
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBlockBuffer.Slice

*Structure*

A slice of a `CMBlockBuffer` instance.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Slice
```

## Overview

> **Important**
>
> Long-term storage of `CMBlockBuffer.Slice` instances is discouraged. A slice holds a reference to the entire storage of a larger block buffer, not just to the portion it presents, even after the original buffer’s lifetime ends. Long-term storage of a slice may therefore prolong the lifetime of bytes that are no longer otherwise accessible, which can appear to be memory and object leakage.

## Relationships

### Conforms To

- [`CMBlockBufferProtocol`](../cmblockbufferprotocol.md) — A protocol for objects that operate on a range of a block buffer.
- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.

## See Also

### Data Types

- [`CMBlockBuffer.Error`](error.md) — A structure that defines block buffer errors.
- [`CMBlockBuffer.Flags`](flags.md) — A structure that defines feature and control flags.
