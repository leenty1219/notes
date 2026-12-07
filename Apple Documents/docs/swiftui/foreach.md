---
title: "ForEach"
path: /documentation/swiftui/foreach
url: https://developer.apple.com/documentation/swiftui/foreach
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ForEach

*Structure*

A structure that computes views on demand from an underlying collection of identified data.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct ForEach<Data, ID, Content> where Data : RandomAccessCollection, ID : Hashable
```

## Mentioned in

- [Creating performant scrollable stacks](creating-performant-scrollable-stacks.md)
- [Displaying data in lists](displaying-data-in-lists.md)
- [Grouping data with lazy stack views](grouping-data-with-lazy-stack-views.md)
- [Reordering items in lists, stacks, grids, and custom layouts](reordering-items-in-lists-stacks-grids-and-custom-layouts.md)
- [Picking container views for your content](picking-container-views-for-your-content.md)

## Overview

Use `ForEach` to provide views based on a [`RandomAccessCollection`](../swift/randomaccesscollection.md) of some data type. Either the collection’s elements must conform to [`Identifiable`](../swift/identifiable.md) or you need to provide an `id` parameter to the `ForEach` initializer.

The following example creates a `NamedFont` type that conforms to [`Identifiable`](../swift/identifiable.md), and an array of this type called `namedFonts`. A `ForEach` instance iterates over the array, producing new [`Text`](text.md) instances that display examples of each SwiftUI [`Font`](font.md) style provided in the array.

```swift
private struct NamedFont: Identifiable {
    let name: String
    let font: Font
    var id: String { name }
}

private let namedFonts: [NamedFont] = [
    NamedFont(name: "Large Title", font: .largeTitle),
    NamedFont(name: "Title", font: .title),
    NamedFont(name: "Headline", font: .headline),
    NamedFont(name: "Body", font: .body),
    NamedFont(name: "Caption", font: .caption)
]

var body: some View {
    ForEach(namedFonts) { namedFont in
        Text(namedFont.name)
            .font(namedFont.font)
    }
}
```

![A vertically arranged stack of labels showing various standard fonts,](https://developer.apple.com/images/com.apple.SwiftUI/SwiftUI-ForEach-fonts@2x.png)

Some containers like [`List`](list.md) or [`LazyVStack`](lazyvstack.md) will query the elements within a for each lazily. To obtain maximal performance, ensure that the view created from each element in the collection represents a constant number of views.

For example, the following view uses an if statement which means each element of the collection can represent either 1 or 0 views, a non-constant number.

```swift
ForEach(namedFonts) { namedFont in
    if namedFont.name.count != 2 {
        Text(namedFont.name)
    }
}
```

You can make the above view represent a constant number of views by wrapping the condition in a [`VStack`](vstack.md), an [`HStack`](hstack.md), or a [`ZStack`](zstack.md).

```swift
ForEach(namedFonts) { namedFont in
    VStack {
        if namedFont.name.count != 2 {
            Text(namedFont.name)
        }
    }
}
```

When enabling the following launch argument, SwiftUI will log when it encounters a view that produces a non-constant number of views in these containers:

```swift
-LogForEachSlowPath YES
```

## Topics

### Creating a collection

- [`init(_:)`](foreach/init(__)~00a2b9.md) — Creates an instance that uniquely identifies and creates table rows across updates based on the identity of the underlying data.
- [`init(_:content:)`](foreach/init(__content_)~c2c4c8.md) — Creates an instance that uniquely identifies and creates map content across updates based on the identity of the underlying data.
- [`init(_:id:content:)`](foreach/init(__id_content_)~722060.md) — Creates an instance that uniquely identifies and creates map content across updates based on the provided key path to the underlying data’s identifier.
- [`init(sections:content:)`](foreach/init(sections_content_)~1c2690.md) — Creates an instance that uniquely identifies and creates views across updates based on the sections of a given view.
- [`init(subviews:content:)`](foreach/init(subviews_content_)~220e23.md) — Creates an instance that uniquely identifies and creates views across updates based on the subviews of a given view.

### Creating an editable collection

- [`init(_:editActions:content:)`](foreach/init(__editactions_content_)~911655.md) — Creates an instance that uniquely identifies and creates views across updates based on the identity of the underlying data.
- [`init(_:id:editActions:content:)`](foreach/init(__id_editactions_content_)~156743.md) — Creates an instance that uniquely identifies and creates views across updates based on the identity of the underlying data.

### Accessing content

- [`content`](foreach/content.md) — A function to create content on demand using the underlying data.
- [`data`](foreach/data.md) — The collection of underlying identified data that SwiftUI uses to create views dynamically.

## Relationships

### Conforms To

- [`AccessibilityRotorContent`](accessibilityrotorcontent.md) — Content within an accessibility rotor.
- [`AttachmentContent`](../realitykit/attachmentcontent.md) — A type that provides content for an attachment content builder.
- [`Chart3DContent`](../charts/chart3dcontent.md) — A type that represents the three-dimensional content that you draw on a chart.
- [`ChartContent`](../charts/chartcontent.md) — A type that represents the content that you draw on a chart.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomizableToolbarContent`](customizabletoolbarcontent.md) — Conforming types represent items that can be placed in various locations in a customizable toolbar.
- [`DynamicMapContent`](../mapkit/dynamicmapcontent.md) — A  type of view that generates views from an underlying collection of data.
- [`DynamicTableRowContent`](dynamictablerowcontent.md) — A type of table row content that generates table rows from an underlying collection of data.
- [`DynamicViewContent`](dynamicviewcontent.md) — A type of view that generates views from an underlying collection of data.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`MapContent`](../mapkit/mapcontent.md) — A protocol used to construct map content such as controls, markers, and annotations.
- [`SceneAccessoryContent`](sceneaccessorycontent.md) — Conforming types represent items which define content for scene accessories.
- [`TabContent`](tabcontent.md) — A type that provides content for programmatically selectable tabs in a tab view.
- [`TableRowContent`](tablerowcontent.md) — A type used to represent table rows.
- [`ToolbarContent`](toolbarcontent.md) — Conforming types represent items that can be placed in various locations in a toolbar.
- [`View`](view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Iterating over dynamic data

- [`ForEachSectionCollection`](foreachsectioncollection.md) — A collection which allows a view to be treated as a collection of its sections in a for each loop.
- [`ForEachSubviewCollection`](foreachsubviewcollection.md) — A collection which allows a view to be treated as a collection of its subviews in a for each loop.
- [`DynamicViewContent`](dynamicviewcontent.md) — A type of view that generates views from an underlying collection of data.
