---
title: "sharedBackgroundVisibility(_:)"
path: /documentation/swiftui/customizabletoolbarcontent/sharedbackgroundvisibility(_:)
url: https://developer.apple.com/documentation/swiftui/customizabletoolbarcontent/sharedbackgroundvisibility(_:)
kind: method
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+"
---

# sharedBackgroundVisibility(_:)

*Instance Method*

Controls the visibility of the glass background effect on items in the toolbar. In certain contexts, such as the navigation bar on iOS and the window toolbar on macOS, toolbar items will be given a glass background effect that is shared with other items in the same logical grouping.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+

```swift
nonisolated func sharedBackgroundVisibility(_ visibility: Visibility) -> some CustomizableToolbarContent

```

## Parameters

- `visibility`: The visibility of the background effect.

## Discussion

This modifier adjusts the visibility of that effect. Hiding the effect will cause the item to be placed in its own grouping.

```swift
ContentView()
    .toolbar(id: "main") {
        ToolbarItem(id: "build-status", placement: principal) {
            BuildStatus()
        }
        .sharedBackgroundVisibility(.hidden)
    }
```

## See Also

### Setting visibility

- [`hidden(_:)`](hidden(__)~8d5dfe.md) — Hides a toolbar item within its toolbar.
- [`visibilityPriority(_:)`](visibilitypriority(__)~f36d8b.md) — Defines the visibility priority for a toolbar item.
