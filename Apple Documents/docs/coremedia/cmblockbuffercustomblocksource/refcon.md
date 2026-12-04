---
title: "refCon"
path: /documentation/coremedia/cmblockbuffercustomblocksource/refcon
url: https://developer.apple.com/documentation/coremedia/cmblockbuffercustomblocksource/refcon
kind: property
module: Core Media
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+"
---

# refCon

*Instance Property*

Contextual information passed to both the allocate and free function calls.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 6.0+

```swift
var refCon: UnsafeMutableRawPointer?
```

## See Also

### Properties

- [`AllocateBlock`](allocateblock.md) — The function to allocate memory.
- [`FreeBlock`](freeblock.md) — A function to call once when the `CMBlockBuffer` is disposed.
- [`version`](version.md)
