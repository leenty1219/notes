---
title: "dispatch_data_t"
path: /documentation/dispatch/dispatch_data_t
url: https://developer.apple.com/documentation/dispatch/dispatch_data_t
kind: typealias
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# dispatch_data_t

*Type Alias*

An immutable object representing a contiguous or sparse region of memory.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias dispatch_data_t = __DispatchData
```

## Discussion

Any direct access to the memory in a dispatch data object must not modify that memory.

In 64-bit apps, you may cast a [`dispatch_data_t`](dispatch_data_t.md) type to an [`NSData`](../foundation/nsdata.md) object. However, you may not perform a reverse cast — that is, cast an [`NSData`](../foundation/nsdata.md) object to a [`dispatch_data_t`](dispatch_data_t.md) type.
