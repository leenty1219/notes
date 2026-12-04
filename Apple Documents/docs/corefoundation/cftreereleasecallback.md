---
title: "CFTreeReleaseCallBack"
path: /documentation/corefoundation/cftreereleasecallback
url: https://developer.apple.com/documentation/corefoundation/cftreereleasecallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTreeReleaseCallBack

*Type Alias*

Callback function used to release a previously retained program-defined information pointer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFTreeReleaseCallBack = (UnsafeRawPointer?) -> Void
```

## Parameters

- `info`: The program-supplied information pointer provided in a [`CFTreeContext`](cftreecontext.md) structure.

## See Also

### Callbacks

- [`CFTreeApplierFunction`](cftreeapplierfunction.md) — Type of the callback function used by the CFTree apply function.
- [`CFTreeCopyDescriptionCallBack`](cftreecopydescriptioncallback.md) — Callback function used to provide a description of the program-defined information pointer.
- [`CFTreeRetainCallBack`](cftreeretaincallback.md) — Callback function used to retain a program-defined information pointer.
