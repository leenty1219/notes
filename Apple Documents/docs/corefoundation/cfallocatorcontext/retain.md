---
title: "retain"
path: /documentation/corefoundation/cfallocatorcontext/retain
url: https://developer.apple.com/documentation/corefoundation/cfallocatorcontext/retain
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# retain

*Instance Property*

A prototype for a function callback that retains the data pointed to by the `info` field. In implementing this function, retain the data you have defined for the allocator context in this field. (This might make sense only if the data is a Core Foundation object.) You may set this function pointer to `NULL`.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var retain: CFAllocatorRetainCallBack!
```
