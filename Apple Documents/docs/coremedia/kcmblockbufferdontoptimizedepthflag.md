---
title: "kCMBlockBufferDontOptimizeDepthFlag"
path: /documentation/coremedia/kcmblockbufferdontoptimizedepthflag
url: https://developer.apple.com/documentation/coremedia/kcmblockbufferdontoptimizedepthflag
kind: var
module: Core Media
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCMBlockBufferDontOptimizeDepthFlag

*Global Variable*

Passed to block buffers to suppress reference depth optimization.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCMBlockBufferDontOptimizeDepthFlag: CMBlockBufferFlags { get }
```

## See Also

### Constants

- [`kCMBlockBufferAssureMemoryNowFlag`](kcmblockbufferassurememorynowflag.md) — When passed to routines that accept block allocators, causes the memory block to be allocated immediately.
- [`kCMBlockBufferAlwaysCopyDataFlag`](kcmblockbufferalwayscopydataflag.md) — Used with [`CMBlockBuffer`](cmblockbuffer.md) to cause it to always produce an allocated copy of the desired data.
- [`kCMBlockBufferPermitEmptyReferenceFlag`](kcmblockbufferpermitemptyreferenceflag.md) — Passed to [`CMBlockBuffer`](cmblockbuffer.md) and [`CMBlockBuffer`](cmblockbuffer.md) to allow references into a `CMBlockBuffer` that may not yet be populated.
