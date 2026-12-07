---
title: "kCMBlockBufferAssureMemoryNowFlag"
path: /documentation/coremedia/kcmblockbufferassurememorynowflag
url: https://developer.apple.com/documentation/coremedia/kcmblockbufferassurememorynowflag
kind: var
module: Core Media
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCMBlockBufferAssureMemoryNowFlag

*Global Variable*

When passed to routines that accept block allocators, causes the memory block to be allocated immediately.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCMBlockBufferAssureMemoryNowFlag: CMBlockBufferFlags { get }
```

## See Also

### Constants

- [`kCMBlockBufferAlwaysCopyDataFlag`](kcmblockbufferalwayscopydataflag.md) — Used with [`CMBlockBuffer`](cmblockbuffer.md) to cause it to always produce an allocated copy of the desired data.
- [`kCMBlockBufferDontOptimizeDepthFlag`](kcmblockbufferdontoptimizedepthflag.md) — Passed to block buffers to suppress reference depth optimization.
- [`kCMBlockBufferPermitEmptyReferenceFlag`](kcmblockbufferpermitemptyreferenceflag.md) — Passed to [`CMBlockBuffer`](cmblockbuffer.md) and [`CMBlockBuffer`](cmblockbuffer.md) to allow references into a `CMBlockBuffer` that may not yet be populated.
