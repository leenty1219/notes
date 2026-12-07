---
title: "setActionName(_:)"
path: /documentation/foundation/undomanager/setactionname(_:)-8lzip
url: https://developer.apple.com/documentation/foundation/undomanager/setactionname(_:)-8lzip
kind: method
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# setActionName(_:)

*Instance Method*

Sets the name of the action associated with the Undo or Redo command.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func setActionName(_ actionName: String)
```

## Parameters

- `actionName`: The name of the action.

## Discussion

If `actionName` is an empty string, the undo manager removes the action name currently associated with the menu command.

## See Also

### Managing the action name

- [`undoActionName`](undoactionname.md) — The name identifying the undo action.
- [`redoActionName`](redoactionname.md) — The name identifying the redo action.
- [`setActionName(_:)`](setactionname(__)-cci9~19456b.md) — Sets the name of the action associated with the Undo or Redo command using a localized string resource.
