---
title: "redoMenuItemTitle"
path: /documentation/foundation/undomanager/redomenuitemtitle
url: https://developer.apple.com/documentation/foundation/undomanager/redomenuitemtitle
kind: property
module: Foundation
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# redoMenuItemTitle

*Instance Property*

The title of the Redo menu command, such as Redo Paste.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var redoMenuItemTitle: String { get }
```

## Discussion

Returns “Redo” if no action name has been assigned or `nil` if there is nothing to redo.

## See Also

### Getting and localizing the menu item title

- [`undoMenuItemTitle`](undomenuitemtitle.md) — The title of the Undo menu command, such as Undo Paste.
- [`undoMenuTitle(forUndoActionName:)`](undomenutitle(forundoactionname_)~31f2ac.md) — Returns the localized title of the Undo menu command for the identified action.
- [`redoMenuTitle(forUndoActionName:)`](redomenutitle(forundoactionname_)~2df984.md) — Returns the localized title of the Redo menu command for the identified action.
