---
title: "EmptyView"
path: /documentation/swiftui/emptyview
url: https://developer.apple.com/documentation/swiftui/emptyview
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# EmptyView

*Structure*

A view that doesn’t contain any content.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen nonisolated struct EmptyView
```

## Overview

You will rarely, if ever, need to create an `EmptyView` directly. Instead, `EmptyView` represents the absence of a view.

SwiftUI uses `EmptyView` in situations where a SwiftUI view type defines one or more child views with generic parameters, and allows the child views to be absent. When absent, the child view’s type in the generic type parameter is `EmptyView`.

The following example creates an indeterminate [`ProgressView`](progressview.md) without a label. The [`ProgressView`](progressview.md) type declares two generic parameters, `Label` and `CurrentValueLabel`, for the types used by its subviews. When both subviews are absent, like they are here, the resulting type is `ProgressView<EmptyView, EmptyView>`, as indicated by the example’s output:

```swift
let progressView = ProgressView()
print("\(type(of:progressView))")
// Prints: ProgressView<EmptyView, EmptyView>
```

## Topics

### Creating an empty view

- [`init()`](emptyview/init().md) — Creates an empty view.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`ChartContent`](../charts/chartcontent.md) — A type that represents the content that you draw on a chart.
- [`Commands`](commands.md) — Conforming types represent a group of related commands that can be exposed to the user via the main menu on macOS and key commands on iOS.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomizableToolbarContent`](customizabletoolbarcontent.md) — Conforming types represent items that can be placed in various locations in a customizable toolbar.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`HomeContent`](../homeextensions/homecontent.md) — A type that represents content that your extension provides to the Home app.
- [`SceneAccessoryContent`](sceneaccessorycontent.md) — Conforming types represent items which define content for scene accessories.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`ToolbarContent`](toolbarcontent.md) — Conforming types represent items that can be placed in various locations in a toolbar.
- [`View`](view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Supporting view types

- [`AnyView`](anyview.md) — A type-erased view.
- [`EquatableView`](equatableview.md) — A view type that compares itself against its previous value and prevents its child updating if its new value is the same as its old value.
- [`SubscriptionView`](subscriptionview.md) — A view that subscribes to a publisher with an action.
- [`TupleView`](tupleview.md) — A View created from a swift tuple of View values.
