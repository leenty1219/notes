---
title: "isUndoing"
path: /documentation/foundation/undomanager/isundoing
url: https://developer.apple.com/documentation/foundation/undomanager/isundoing
kind: property
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isUndoing

*Instance Property*

Returns a Boolean value that indicates whether the manager is in the process of performing an undo action.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isUndoing: Bool { get }
```

## Discussion

The value is [`true`](../../swift/true.md) if the manager is performing its [`undo()`](undo().md) or [`undoNestedGroup()`](undonestedgroup().md) method, otherwise [`false`](../../swift/false.md).

## See Also

### Checking whether undo or redo is in process

- [`isRedoing`](isredoing.md) — Returns a Boolean value that indicates whether the manager is in the process of performing a redo action.
