---
title: "CFTreeApplierFunction"
path: /documentation/corefoundation/cftreeapplierfunction
url: https://developer.apple.com/documentation/corefoundation/cftreeapplierfunction
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFTreeApplierFunction

*Type Alias*

Type of the callback function used by the CFTree apply function.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFTreeApplierFunction = (UnsafeRawPointer?, UnsafeMutableRawPointer?) -> Void
```

## Parameters

- `value`: The current child of a tree that is being iterated.
- `context`: The program-defined context parameter that was passed to the applier function.

## Discussion

This callback is used by the [`CFTreeApplyFunctionToChildren(_:_:_:)`](cftreeapplyfunctiontochildren(______)~bc1cad.md) applier function.

## See Also

### Callbacks

- [`CFTreeCopyDescriptionCallBack`](cftreecopydescriptioncallback.md) — Callback function used to provide a description of the program-defined information pointer.
- [`CFTreeReleaseCallBack`](cftreereleasecallback.md) — Callback function used to release a previously retained program-defined information pointer.
- [`CFTreeRetainCallBack`](cftreeretaincallback.md) — Callback function used to retain a program-defined information pointer.
