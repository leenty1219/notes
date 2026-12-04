---
title: "AllocateBlock"
path: /documentation/coremedia/cmblockbuffercustomblocksource/allocateblock
url: https://developer.apple.com/documentation/coremedia/cmblockbuffercustomblocksource/allocateblock
kind: property
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# AllocateBlock

*Instance Property*

The function to allocate memory.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
var AllocateBlock: ((UnsafeMutableRawPointer?, Int) -> UnsafeMutableRawPointer?)?
```

## See Also

### Properties

- [`FreeBlock`](freeblock.md) — A function to call once when the `CMBlockBuffer` is disposed.
- [`refCon`](refcon.md) — Contextual information passed to both the allocate and free function calls.
- [`version`](version.md)
