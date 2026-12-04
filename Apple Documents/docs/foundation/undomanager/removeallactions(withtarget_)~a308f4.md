---
title: "removeAllActions(withTarget:)"
path: /documentation/foundation/undomanager/removeallactions(withtarget:)
url: https://developer.apple.com/documentation/foundation/undomanager/removeallactions(withtarget:)
kind: method
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# removeAllActions(withTarget:)

*Instance Method*

Clears the undo and redo stacks of all operations involving the specified target as the recipient of the undo message.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func removeAllActions(withTarget target: Any)
```

## Parameters

- `target`: The recipient of the undo messages to be removed.

## Discussion

Doesn’t re-enable the manager if it’s disabled.

## See Also

### Related Documentation

- [`enableUndoRegistration()`](enableundoregistration().md) — Enables the recording of undo operations.

### Clearing undo operations

- [`removeAllActions()`](removeallactions().md) — Clears the undo and redo stacks and reenables the manager.
