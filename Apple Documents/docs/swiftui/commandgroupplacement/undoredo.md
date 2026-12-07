---
title: "undoRedo"
path: /documentation/swiftui/commandgroupplacement/undoredo
url: https://developer.apple.com/documentation/swiftui/commandgroupplacement/undoredo
kind: property
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+"
---

# undoRedo

*Type Property*

Placement for commands that control the Undo Manager.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, visionOS 1.0+

```swift
static let undoRedo: CommandGroupPlacement
```

## Discussion

By default, this group includes the following commands in macOS:

- Undo
- Redo

## See Also

### Content updates

- [`pasteboard`](pasteboard.md) — Placement for commands that interact with the Clipboard and manipulate content that is currently selected in the app’s view hierarchy.
- [`textEditing`](textediting.md) — Placement for commands that manipulate and transform text selections.
- [`textFormatting`](textformatting.md) — Placement for commands that manipulate and transform the styles applied to text selections.
