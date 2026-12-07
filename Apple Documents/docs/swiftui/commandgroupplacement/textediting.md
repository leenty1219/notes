---
title: "textEditing"
path: /documentation/swiftui/commandgroupplacement/textediting
url: https://developer.apple.com/documentation/swiftui/commandgroupplacement/textediting
kind: property
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# textEditing

*Type Property*

Placement for commands that manipulate and transform text selections.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
static let textEditing: CommandGroupPlacement
```

## Discussion

By default, this group includes the following commands in macOS:

- Find submenu
- Spelling and Grammar submenu
- Substitutions submenu
- Transformations submenu
- Speech submenu

## See Also

### Content updates

- [`pasteboard`](pasteboard.md) — Placement for commands that interact with the Clipboard and manipulate content that is currently selected in the app’s view hierarchy.
- [`textFormatting`](textformatting.md) — Placement for commands that manipulate and transform the styles applied to text selections.
- [`undoRedo`](undoredo.md) — Placement for commands that control the Undo Manager.
