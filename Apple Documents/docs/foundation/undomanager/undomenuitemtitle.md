---
title: "undoMenuItemTitle"
path: /documentation/foundation/undomanager/undomenuitemtitle
url: https://developer.apple.com/documentation/foundation/undomanager/undomenuitemtitle
kind: property
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# undoMenuItemTitle

*Instance Property*

The title of the Undo menu command, such as Undo Paste.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var undoMenuItemTitle: String { get }
```

## Discussion

Returns “Undo” if no action name has been assigned or `nil` if there is nothing to undo.

## See Also

### Getting and localizing the menu item title

- [`redoMenuItemTitle`](redomenuitemtitle.md) — The title of the Redo menu command, such as Redo Paste.
- [`undoMenuTitle(forUndoActionName:)`](undomenutitle(forundoactionname_)~31f2ac.md) — Returns the localized title of the Undo menu command for the identified action.
- [`redoMenuTitle(forUndoActionName:)`](redomenutitle(forundoactionname_)~2df984.md) — Returns the localized title of the Redo menu command for the identified action.
