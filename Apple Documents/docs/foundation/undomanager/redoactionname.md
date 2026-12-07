---
title: "redoActionName"
path: /documentation/foundation/undomanager/redoactionname
url: https://developer.apple.com/documentation/foundation/undomanager/redoactionname
kind: property
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# redoActionName

*Instance Property*

The name identifying the redo action.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var redoActionName: String { get }
```

## Discussion

The redo action name. Returns an empty string (`@""`) if no action name has been assigned or if there is nothing to redo.

For example, if the menu title is “Redo Delete,” the string returned is “Delete.”

## See Also

### Managing the action name

- [`undoActionName`](undoactionname.md) — The name identifying the undo action.
- [`setActionName(_:)`](setactionname(__)-cci9~19456b.md) — Sets the name of the action associated with the Undo or Redo command using a localized string resource.
- [`setActionName(_:)`](setactionname(__)-8lzip~6aa703.md) — Sets the name of the action associated with the Undo or Redo command.
