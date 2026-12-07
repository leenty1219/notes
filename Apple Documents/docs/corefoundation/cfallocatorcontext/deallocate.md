---
title: "deallocate"
path: /documentation/corefoundation/cfallocatorcontext/deallocate
url: https://developer.apple.com/documentation/corefoundation/cfallocatorcontext/deallocate
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# deallocate

*Instance Property*

A prototype for a function callback that deallocates a given block of memory. In implementing this function, make the block of memory pointed to by `ptr` available for subsequent reuse by the allocator but unavailable for continued use by the program. The `ptr` parameter cannot be `NULL` and if the `ptr` parameter is not a block of memory that has been previously allocated by the allocator, the results are undefined; abnormal program termination can occur. You can set this callback to `NULL`, in which case the [`CFAllocatorDeallocate(_:_:)`](../cfallocatordeallocate(____)~31035d.md) function has no effect.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var deallocate: CFAllocatorDeallocateCallBack!
```
