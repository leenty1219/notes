---
title: "CustomizableToolbarContent"
path: /documentation/swiftui/customizabletoolbarcontent
url: https://developer.apple.com/documentation/swiftui/customizabletoolbarcontent
kind: protocol
module: SwiftUI
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# CustomizableToolbarContent

*Protocol*

Conforming types represent items that can be placed in various locations in a customizable toolbar.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
protocol CustomizableToolbarContent : ToolbarContent where Self.Body : CustomizableToolbarContent
```

## Topics

### Using default options

- [`defaultCustomization(_:options:)`](customizabletoolbarcontent/defaultcustomization(__options_)~09c46e.md) — Configures the way customizable toolbar items with the default behavior behave.
- [`defaultCustomization()`](customizabletoolbarcontent/defaultcustomization().md) — Configures customizable toolbar content with the default visibility and options. *(deprecated)*

### Customizing behaviors

- [`axisBehavior(_:)`](customizabletoolbarcontent/axisbehavior(__)~bae41e.md) — The bar axis behavior of the toolbar item.
- [`customizationBehavior(_:)`](customizabletoolbarcontent/customizationbehavior(__)~520ad8.md) — Configures the customization behavior of customizable toolbar content.

### Setting visibility

- [`hidden(_:)`](customizabletoolbarcontent/hidden(__)~8d5dfe.md) — Hides a toolbar item within its toolbar.
- [`sharedBackgroundVisibility(_:)`](customizabletoolbarcontent/sharedbackgroundvisibility(__)~0eb48b.md) — Controls the visibility of the glass background effect on items in the toolbar. In certain contexts, such as the navigation bar on iOS and the window toolbar on macOS, toolbar items will be given a glass background effect that is shared ...
- [`visibilityPriority(_:)`](customizabletoolbarcontent/visibilitypriority(__)~f36d8b.md) — Defines the visibility priority for a toolbar item.

### Coordinating with animations

- [`matchedTransitionSource(id:in:)`](customizabletoolbarcontent/matchedtransitionsource(id_in_)~2eb237.md) — Identifies this toolbar content as the source of a navigation transition, such as a zoom transition.

### Adjusting content margins

- [`contentMarginsRemoved(_:)`](customizabletoolbarcontent/contentmarginsremoved(__)~3fe30a.md) — Configures whether the content margins are removed.

## Relationships

### Inherits From

- [`ToolbarContent`](toolbarcontent.md) — Conforming types represent items that can be placed in various locations in a toolbar.

### Conforming Types

- [`EmptyView`](emptyview.md) — A view that doesn’t contain any content.
- [`ForEach`](foreach.md) — A structure that computes views on demand from an underlying collection of identified data.
- [`Group`](group.md) — A type that collects multiple instances of a content type — like views, scenes, or commands — into a single unit.
- [`ToolbarItem`](toolbaritem.md) — A model that represents an item which can be placed in the toolbar or navigation bar.
- [`ToolbarOverflowMenu`](toolbaroverflowmenu.md) — The overflow menu of a toolbar.
- [`ToolbarSpacer`](toolbarspacer.md) — A standard space item in toolbars.
- [`ToolbarTitleMenu`](toolbartitlemenu.md) — The title menu of a toolbar.
- [`TupleContent`](tuplecontent.md) — Content created from a tuple of content to be treated as siblings.

## See Also

### Populating a customizable toolbar

- [`toolbar(id:content:)`](view/toolbar(id_content_)~7d47a7.md) — Populates the toolbar or navigation bar with the specified items, allowing for user customization.
- [`toolbarItemHidden(_:)`](view/toolbaritemhidden(__)~2bf539.md) — Hides an individual view within a control group toolbar item.
- [`ToolbarCustomizationBehavior`](toolbarcustomizationbehavior.md) — The customization behavior of customizable toolbar content.
- [`ToolbarCustomizationOptions`](toolbarcustomizationoptions.md) — Options that influence the default customization behavior of customizable toolbar content.
- [`SearchToolbarBehavior`](searchtoolbarbehavior.md) — The behavior of a search field in a toolbar.
