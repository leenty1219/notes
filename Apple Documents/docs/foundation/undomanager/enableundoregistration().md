---
title: "enableUndoRegistration()"
path: /documentation/foundation/undomanager/enableundoregistration()
url: https://developer.apple.com/documentation/foundation/undomanager/enableundoregistration()
kind: method
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# enableUndoRegistration()

*Instance Method*

Enables the recording of undo operations.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func enableUndoRegistration()
```

## Discussion

Because undo registration is enabled by default, it is often used to balance a prior [`disableUndoRegistration()`](disableundoregistration().md) message. Undo registration isn’t actually re-enabled until an enable message balances the last disable message in effect. Raises an `NSInternalInconsistencyException` if invoked while no [`disableUndoRegistration()`](disableundoregistration().md) message is in effect.

## See Also

### Enabling and disabling undo

- [`disableUndoRegistration()`](disableundoregistration().md) — Disables the recording of undo operations.
- [`isUndoRegistrationEnabled`](isundoregistrationenabled.md) — A Boolean value that indicates whether the recording of undo operations is enabled.
