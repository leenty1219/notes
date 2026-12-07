---
title: "CFMachPortInvalidationCallBack"
path: /documentation/corefoundation/cfmachportinvalidationcallback
url: https://developer.apple.com/documentation/corefoundation/cfmachportinvalidationcallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMachPortInvalidationCallBack

*Type Alias*

Callback invoked when a CFMachPort object is invalidated.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFMachPortInvalidationCallBack = (CFMachPort?, UnsafeMutableRawPointer?) -> Void
```

## Parameters

- `port`: The CFMachPort object that has been invalidated.
- `info`: The `info` member of the [`CFMachPortContext`](cfmachportcontext.md) structure used when creating `port`.

## Discussion

Your callback should free any resources allocated for `port`.

You specify this callback with [`CFMachPortSetInvalidationCallBack(_:_:)`](cfmachportsetinvalidationcallback(____)~d40062.md).

## See Also

### Callbacks

- [`CFMachPortCallBack`](cfmachportcallback.md) — Callback invoked to process a message received on a CFMachPort object.
