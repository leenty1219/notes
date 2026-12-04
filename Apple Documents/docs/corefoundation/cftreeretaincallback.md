---
title: "CFTreeRetainCallBack"
path: /documentation/corefoundation/cftreeretaincallback
url: https://developer.apple.com/documentation/corefoundation/cftreeretaincallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTreeRetainCallBack

*Type Alias*

Callback function used to retain a program-defined information pointer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFTreeRetainCallBack = (UnsafeRawPointer?) -> UnsafeRawPointer?
```

## Parameters

- `info`: The program-supplied information pointer provided in a [`CFTreeContext`](cftreecontext.md) structure.

## Return Value

The value to use whenever the information pointer is retained, which is usually the `info` parameter passed to this callback, but may be a different value if a different value should be used.

## See Also

### Callbacks

- [`CFTreeApplierFunction`](cftreeapplierfunction.md) — Type of the callback function used by the CFTree apply function.
- [`CFTreeCopyDescriptionCallBack`](cftreecopydescriptioncallback.md) — Callback function used to provide a description of the program-defined information pointer.
- [`CFTreeReleaseCallBack`](cftreereleasecallback.md) — Callback function used to release a previously retained program-defined information pointer.
