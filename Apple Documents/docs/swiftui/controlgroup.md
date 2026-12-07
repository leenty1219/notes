---
title: "ControlGroup"
path: /documentation/swiftui/controlgroup
url: https://developer.apple.com/documentation/swiftui/controlgroup
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+, visionOS 1.0+"
---

# ControlGroup

*Structure*

A container view that displays semantically-related controls in a visually-appropriate manner for the context

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+, visionOS 1.0+

```swift
nonisolated struct ControlGroup<Content> where Content : View
```

## Mentioned in

- [Populating SwiftUI menus with adaptive controls](populating-swiftui-menus-with-adaptive-controls.md)

## Overview

You can provide an optional label to this view that describes its children. This view may be used in different ways depending on the surrounding context. For example, when you place the control group in a toolbar item, SwiftUI uses the label when the group is moved to the toolbar’s overflow menu.

```swift
ContentView()
    .toolbar(id: "items") {
        ToolbarItem(id: "media") {
            ControlGroup {
                MediaButton()
                ChartButton()
                GraphButton()
            } label: {
                Label("Plus", systemImage: "plus")
            }
        }
    }
```

## Topics

### Creating a control group

- [`init(content:)`](controlgroup/init(content_)~f6279a.md) — Creates a new ControlGroup with the specified children
- [`init(content:label:)`](controlgroup/init(content_label_)~288fb1.md) — Creates a new control group with the specified content and a label.
- [`init(_:content:)`](controlgroup/init(__content_)~c2c4c8.md) — Creates a new control group with the specified content that generates its label from a string.

### Creating a control group with an image

- [`init(_:image:content:)`](controlgroup/init(__image_content_)~e3a3ee.md) — Creates a new control group with the specified content that generates its label from a localized string resource and image resource.
- [`init(_:systemImage:content:)`](controlgroup/init(__systemimage_content_)~e6c85a.md) — Creates a new control group with the specified content that generates its label from a string and image name.

### Creating a configured control group

- [`init(_:)`](controlgroup/init(__)~00a2b9.md) — Creates a control group based on a style configuration.

### Supporting types

- [`LabeledControlGroupContent`](labeledcontrolgroupcontent.md) — A view that represents the body of a control group with a specified label.

## Relationships

### Conforms To

- [`View`](view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Presenting a group of controls

- [`controlGroupStyle(_:)`](view/controlgroupstyle(__)~2e8f5e.md) — Sets the style for control groups within this view.
