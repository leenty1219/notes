---
title: "undoActionName"
path: /documentation/foundation/undomanager/undoactionname
url: https://developer.apple.com/documentation/foundation/undomanager/undoactionname
kind: property
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# undoActionName

*Instance Property*

The name identifying the undo action.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var undoActionName: String { get }
```

## Discussion

The undo action name. Returns an empty string (`@""`) if no action name has been assigned or if there is nothing to undo.

For example, if the menu title is “Undo Delete,” the string returned is “Delete.”

## See Also

### Managing the action name

- [`redoActionName`](redoactionname.md) — The name identifying the redo action.
- [`setActionName(_:)`](setactionname(__)-cci9~19456b.md) — Sets the name of the action associated with the Undo or Redo command using a localized string resource.
- [`setActionName(_:)`](setactionname(__)-8lzip~6aa703.md) — Sets the name of the action associated with the Undo or Redo command.
