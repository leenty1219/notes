---
title: "isValid"
path: /documentation/foundation/port/isvalid
url: https://developer.apple.com/documentation/foundation/port/isvalid
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isValid

*Instance Property*

A Boolean value that indicates whether the receiver is valid.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isValid: Bool { get }
```

## Discussion

[`false`](../../swift/false.md) if the receiver is known to be invalid, otherwise [`true`](../../swift/true.md).

An `NSPort` object becomes invalid when its underlying communication resource, which is operating system dependent, is closed or damaged.

## See Also

### Validation

- [`invalidate()`](invalidate().md) — Marks the receiver as invalid and posts an [`didBecomeInvalidNotification`](didbecomeinvalidnotification.md) to the default notification center.
