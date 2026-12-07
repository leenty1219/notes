---
title: "undoMenuTitle(forUndoActionName:)"
path: /documentation/foundation/undomanager/undomenutitle(forundoactionname:)
url: https://developer.apple.com/documentation/foundation/undomanager/undomenutitle(forundoactionname:)
kind: method
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# undoMenuTitle(forUndoActionName:)

*Instance Method*

Returns the localized title of the Undo menu command for the identified action.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func undoMenuTitle(forUndoActionName actionName: String) -> String
```

## Parameters

- `actionName`: The name of the undo action.

## Return Value

The localized title of the undo menu item.

## Discussion

Override this method if you want to customize the localization behavior. This method is invoked by [`undoMenuItemTitle`](undomenuitemtitle.md).

## See Also

### Getting and localizing the menu item title

- [`undoMenuItemTitle`](undomenuitemtitle.md) — The title of the Undo menu command, such as Undo Paste.
- [`redoMenuItemTitle`](redomenuitemtitle.md) — The title of the Redo menu command, such as Redo Paste.
- [`redoMenuTitle(forUndoActionName:)`](redomenutitle(forundoactionname_)~2df984.md) — Returns the localized title of the Redo menu command for the identified action.
