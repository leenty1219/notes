---
title: "isUndoRegistrationEnabled"
path: /documentation/foundation/undomanager/isundoregistrationenabled
url: https://developer.apple.com/documentation/foundation/undomanager/isundoregistrationenabled
kind: property
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isUndoRegistrationEnabled

*Instance Property*

A Boolean value that indicates whether the recording of undo operations is enabled.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isUndoRegistrationEnabled: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if registration is enabled; otherwise, [`false`](../../swift/false.md).

The default is [`true`](../../swift/true.md).

## See Also

### Enabling and disabling undo

- [`disableUndoRegistration()`](disableundoregistration().md) — Disables the recording of undo operations.
- [`enableUndoRegistration()`](enableundoregistration().md) — Enables the recording of undo operations.
