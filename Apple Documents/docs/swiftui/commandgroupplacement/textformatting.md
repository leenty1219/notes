---
title: "textFormatting"
path: /documentation/swiftui/commandgroupplacement/textformatting
url: https://developer.apple.com/documentation/swiftui/commandgroupplacement/textformatting
kind: property
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# textFormatting

*Type Property*

Placement for commands that manipulate and transform the styles applied to text selections.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
static let textFormatting: CommandGroupPlacement
```

## Discussion

By default, this group includes the following commands in macOS:

- Font submenu
- Text submenu

## See Also

### Content updates

- [`pasteboard`](pasteboard.md) — Placement for commands that interact with the Clipboard and manipulate content that is currently selected in the app’s view hierarchy.
- [`textEditing`](textediting.md) — Placement for commands that manipulate and transform text selections.
- [`undoRedo`](undoredo.md) — Placement for commands that control the Undo Manager.
