---
title: "kCMBlockBufferAlwaysCopyDataFlag"
path: /documentation/coremedia/kcmblockbufferalwayscopydataflag
url: https://developer.apple.com/documentation/coremedia/kcmblockbufferalwayscopydataflag
kind: var
module: Core Media
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCMBlockBufferAlwaysCopyDataFlag

*Global Variable*

Used with [`CMBlockBuffer`](cmblockbuffer.md) to cause it to always produce an allocated copy of the desired data.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var kCMBlockBufferAlwaysCopyDataFlag: CMBlockBufferFlags { get }
```

## See Also

### Constants

- [`kCMBlockBufferAssureMemoryNowFlag`](kcmblockbufferassurememorynowflag.md) — When passed to routines that accept block allocators, causes the memory block to be allocated immediately.
- [`kCMBlockBufferDontOptimizeDepthFlag`](kcmblockbufferdontoptimizedepthflag.md) — Passed to block buffers to suppress reference depth optimization.
- [`kCMBlockBufferPermitEmptyReferenceFlag`](kcmblockbufferpermitemptyreferenceflag.md) — Passed to [`CMBlockBuffer`](cmblockbuffer.md) and [`CMBlockBuffer`](cmblockbuffer.md) to allow references into a `CMBlockBuffer` that may not yet be populated.
