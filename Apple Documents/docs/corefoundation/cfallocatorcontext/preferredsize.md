---
title: "preferredSize"
path: /documentation/corefoundation/cfallocatorcontext/preferredsize
url: https://developer.apple.com/documentation/corefoundation/cfallocatorcontext/preferredsize
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# preferredSize

*Instance Property*

A prototype for a function callback that determines whether there is enough free memory to satisfy a request. In implementing this function, return the actual size the allocator is likely to allocate given a request for a block of memory of size `size`. The `hint` argument is a bitfield that you should currently not use.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var preferredSize: CFAllocatorPreferredSizeCallBack!
```
