---
title: "hash"
path: /documentation/corefoundation/cfrunloopsourcecontext/hash
url: https://developer.apple.com/documentation/corefoundation/cfrunloopsourcecontext/hash
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# hash

*Instance Property*

A hash calculation callback for your program-defined `info` pointer. Can be `NULL`.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var hash: ((UnsafeRawPointer?) -> CFHashCode)!
```

## Parameters

- `info`: The `info` member of the [`CFRunLoopSourceContext`](../cfrunloopsourcecontext.md) or [`CFRunLoopSourceContext1`](../cfrunloopsourcecontext1.md) structure that was used when creating the run loop source.

## Return Value

A hash code value for `info`.

## Discussion

If a hash callback is not provided for a source, the `info` pointer is used.

## See Also

### Callbacks

- [`cancel`](cancel.md)
- [`equal`](equal.md) — An equality test callback for your program-defined `info` pointer. Can be `NULL`.
- [`perform`](perform.md) — A perform callback for the run loop source. This callback is called when the source has fired.
- [`schedule`](schedule.md) — A scheduling callback for the run loop source. This callback is called when the source is added to a run loop mode. Can be `NULL`.
