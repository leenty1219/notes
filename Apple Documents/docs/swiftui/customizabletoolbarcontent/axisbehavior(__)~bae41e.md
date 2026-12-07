---
title: "axisBehavior(_:)"
path: /documentation/swiftui/customizabletoolbarcontent/axisbehavior(_:)
url: https://developer.apple.com/documentation/swiftui/customizabletoolbarcontent/axisbehavior(_:)
kind: method
module: SwiftUI
platforms: "iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+, macOS 27.1+, tvOS 27.1+, visionOS 27.1+, watchOS 27.1+"
---

# axisBehavior(_:)

*Instance Method*

The bar axis behavior of the toolbar item.

**Availability:** iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+, macOS 27.1+, tvOS 27.1+, visionOS 27.1+, watchOS 27.1+

```swift
nonisolated func axisBehavior(_ behavior: ToolbarItemAxisBehavior) -> some CustomizableToolbarContent

```

## Parameters

- `behavior`: The axis behavior of the item.

## Discussion

Use this modifier to control which bar axes a toolbar item can appear in.

The following example restricts an item to the horizontal axis. The item can only appear in a horizontal bar.

```swift
.toolbar(id: "main") {
    ToolbarItem(id: "enable") {
        Toggle(isOn: $isOn) { ... }
    }
    .axisBehavior(.horizontalOnly)
}
```

If both horizontal & vertical bars are present and the item is `.verticalPreferred`, the system prefers placing the item vertically.

## See Also

### Customizing behaviors

- [`customizationBehavior(_:)`](customizationbehavior(__)~520ad8.md) — Configures the customization behavior of customizable toolbar content.
