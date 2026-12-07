---
title: "removeAllActions()"
path: /documentation/foundation/undomanager/removeallactions()
url: https://developer.apple.com/documentation/foundation/undomanager/removeallactions()
kind: method
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeAllActions()

*Instance Method*

Clears the undo and redo stacks and reenables the manager.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeAllActions()
```

## See Also

### Related Documentation

- [`enableUndoRegistration()`](enableundoregistration().md) — Enables the recording of undo operations.

### Clearing undo operations

- [`removeAllActions(withTarget:)`](removeallactions(withtarget_)~a308f4.md) — Clears the undo and redo stacks of all operations involving the specified target as the recipient of the undo message.
