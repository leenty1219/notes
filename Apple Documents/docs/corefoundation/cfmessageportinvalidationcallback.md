---
title: "CFMessagePortInvalidationCallBack"
path: /documentation/corefoundation/cfmessageportinvalidationcallback
url: https://developer.apple.com/documentation/corefoundation/cfmessageportinvalidationcallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFMessagePortInvalidationCallBack

*Type Alias*

Callback invoked when a CFMessagePort object is invalidated.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFMessagePortInvalidationCallBack = (CFMessagePort?, UnsafeMutableRawPointer?) -> Void
```

## Parameters

- `ms`: The message port that has been invalidated.
- `info`: The `info` member of the [`CFMessagePortContext`](cfmessageportcontext.md) structure that was used when creating `ms`, if `ms` is a local port; `NULL` if `ms` is a remote port.

## Discussion

Your callback should free any resources allocated for `ms`.

You specify this callback with [`CFMessagePortSetInvalidationCallBack(_:_:)`](cfmessageportsetinvalidationcallback(____)~d1aba0.md).

## See Also

### Callbacks

- [`CFMessagePortCallBack`](cfmessageportcallback.md) — Callback invoked to process a message received on a CFMessagePort object.
