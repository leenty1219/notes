---
title: "disableUndoRegistration()"
path: /documentation/foundation/undomanager/disableundoregistration()
url: https://developer.apple.com/documentation/foundation/undomanager/disableundoregistration()
kind: method
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# disableUndoRegistration()

*Instance Method*

Disables the recording of undo operations.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func disableUndoRegistration()
```

## Discussion

This method disables undos recorded by [`registerUndo(withTarget:selector:object:)`](registerundo(withtarget_selector_object_)~eeb6a1.md) or invocation-based undo.

This method can be invoked multiple times by multiple clients. The [`enableUndoRegistration()`](enableundoregistration().md) method must be invoked an equal number of times to re-enable undo registration.

## See Also

### Enabling and disabling undo

- [`enableUndoRegistration()`](enableundoregistration().md) — Enables the recording of undo operations.
- [`isUndoRegistrationEnabled`](isundoregistrationenabled.md) — A Boolean value that indicates whether the recording of undo operations is enabled.
