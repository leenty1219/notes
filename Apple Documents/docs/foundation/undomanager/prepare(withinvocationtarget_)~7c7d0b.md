---
title: "prepare(withInvocationTarget:)"
path: /documentation/foundation/undomanager/prepare(withinvocationtarget:)
url: https://developer.apple.com/documentation/foundation/undomanager/prepare(withinvocationtarget:)
kind: method
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# prepare(withInvocationTarget:)

*Instance Method*

Prepares the undo manager for invocation-based undo with the given target as the subject of the next undo operation.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func prepare(withInvocationTarget target: Any) -> Any
```

## Parameters

- `target`: The target of the undo operation.

  The undo manager maintains a weak reference to `target`.

## Return Value

A proxy object that forwards messages to the undo manager for recording as undo actions.

## See Also

### Registering undo operations

- [`registerUndo(withTarget:handler:)`](registerundo(withtarget_handler_)~7c10c9.md) — Registers the specified closure to implement a single undo operation that the target receives.
- [`registerUndo(withTarget:selector:object:)`](registerundo(withtarget_selector_object_)~eeb6a1.md) — Registers the selector of the specified target to implement a single undo operation that the target receives.
