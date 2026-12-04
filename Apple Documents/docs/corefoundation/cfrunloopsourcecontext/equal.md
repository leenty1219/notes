---
title: "equal"
path: /documentation/corefoundation/cfrunloopsourcecontext/equal
url: https://developer.apple.com/documentation/corefoundation/cfrunloopsourcecontext/equal
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# equal

*Instance Property*

An equality test callback for your program-defined `info` pointer. Can be `NULL`.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var equal: ((UnsafeRawPointer?, UnsafeRawPointer?) -> DarwinBoolean)!
```

## Parameters

- `info1`: The `info` member of the [`CFRunLoopSourceContext`](../cfrunloopsourcecontext.md) or [`CFRunLoopSourceContext1`](../cfrunloopsourcecontext1.md) structure that was used when creating the first run loop source to test.
- `info2`: The `info` member of the [`CFRunLoopSourceContext`](../cfrunloopsourcecontext.md) or [`CFRunLoopSourceContext1`](../cfrunloopsourcecontext1.md) structure that was used when creating the second run loop source to test.

## Return Value

`true` if `info1` and `info2` should be considered equal; otherwise `false`.

## Discussion

An equality test callback for your program-defined `info` pointer. Can be `NULL`.

## See Also

### Callbacks

- [`cancel`](cancel.md)
- [`hash`](hash.md) — A hash calculation callback for your program-defined `info` pointer. Can be `NULL`.
- [`perform`](perform.md) — A perform callback for the run loop source. This callback is called when the source has fired.
- [`schedule`](schedule.md) — A scheduling callback for the run loop source. This callback is called when the source is added to a run loop mode. Can be `NULL`.
