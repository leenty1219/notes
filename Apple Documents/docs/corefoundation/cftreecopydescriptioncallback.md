---
title: "CFTreeCopyDescriptionCallBack"
path: /documentation/corefoundation/cftreecopydescriptioncallback
url: https://developer.apple.com/documentation/corefoundation/cftreecopydescriptioncallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTreeCopyDescriptionCallBack

*Type Alias*

Callback function used to provide a description of the program-defined information pointer.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFTreeCopyDescriptionCallBack = (UnsafeRawPointer?) -> Unmanaged<CFString>?
```

## Parameters

- `info`: The program-supplied information pointer provided in a [`CFTreeContext`](cftreecontext.md) structure.

## Return Value

A textual description of `info`. The caller is responsible for releasing this object.

## See Also

### Callbacks

- [`CFTreeApplierFunction`](cftreeapplierfunction.md) — Type of the callback function used by the CFTree apply function.
- [`CFTreeReleaseCallBack`](cftreereleasecallback.md) — Callback function used to release a previously retained program-defined information pointer.
- [`CFTreeRetainCallBack`](cftreeretaincallback.md) — Callback function used to retain a program-defined information pointer.
