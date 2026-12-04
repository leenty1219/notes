---
title: "isRedoing"
path: /documentation/foundation/undomanager/isredoing
url: https://developer.apple.com/documentation/foundation/undomanager/isredoing
kind: property
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isRedoing

*Instance Property*

Returns a Boolean value that indicates whether the manager is in the process of performing a redo action.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isRedoing: Bool { get }
```

## Discussion

The value is [`true`](../../swift/true.md) if the manager is performing its [`redo()`](redo().md) method, otherwise [`false`](../../swift/false.md).

## See Also

### Checking whether undo or redo is in process

- [`isUndoing`](isundoing.md) — Returns a Boolean value that indicates whether the manager is in the process of performing an undo action.
