---
title: "ContainerBackgroundPlacement"
path: /documentation/swiftui/containerbackgroundplacement
url: https://developer.apple.com/documentation/swiftui/containerbackgroundplacement
kind: struct
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# ContainerBackgroundPlacement

*Structure*

The placement of a container background.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct ContainerBackgroundPlacement
```

## Overview

This method controls where to place a background that you specify with the [`containerBackground(_:for:)`](view/containerbackground(__for_)~b8a35a.md) or [`containerBackground(for:alignment:content:)`](view/containerbackground(for_alignment_content_)~5063ab.md) modifier.

## Topics

### Getting placements

- [`navigation`](containerbackgroundplacement/navigation.md) — A background placement inside a [`NavigationStack`](navigationstack.md) or [`NavigationSplitView`](navigationsplitview.md).
- [`tabView`](containerbackgroundplacement/tabview.md) — A background placement inside a [`TabView`](tabview.md).
- [`widget`](containerbackgroundplacement/widget.md) — The container background placement for a widget.

### Getting StoreKit placements

- [`subscriptionStore`](containerbackgroundplacement/subscriptionstore.md) — An automatic placement within a subscription store view, based on the view’s context.
- [`subscriptionStoreFullHeight`](containerbackgroundplacement/subscriptionstorefullheight.md) — A background placement that spans the full height of a subscription store view.
- [`subscriptionStoreHeader`](containerbackgroundplacement/subscriptionstoreheader.md) — A background placement behind the marketing content of a subscription store view.

### Type Properties

- [`navigationSplitView`](containerbackgroundplacement/navigationsplitview.md) — A background placement behind the content of a [`NavigationSplitView`](navigationsplitview.md).
- [`window`](containerbackgroundplacement/window.md) — A  background placement inside a [`Window`](window.md) or [`WindowGroup`](windowgroup.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Layering views

- [Adding a background to your view](adding-a-background-to-your-view.md) — Compose a background behind your view and extend it beyond the safe area insets.
- [`ZStack`](zstack.md) — A view that overlays its subviews, aligning them in both axes.
- [`zIndex(_:)`](view/zindex(__)~c7ae4d.md) — Controls the display order of overlapping views.
- [`background(alignment:content:)`](view/background(alignment_content_)~1b8a71.md) — Layers the views that you specify behind this view.
- [`background(_:ignoresSafeAreaEdges:)`](view/background(__ignoressafeareaedges_)~75ba8d.md) — Sets the view’s background to a style.
- [`background(ignoresSafeAreaEdges:)`](view/background(ignoressafeareaedges_)~9915a6.md) — Sets the view’s background to the default background style.
- [`background(_:in:fillStyle:)`](view/background(__in_fillstyle_)~f1017b.md) — Sets the view’s background to an insettable shape filled with a style.
- [`background(in:fillStyle:)`](view/background(in_fillstyle_)~befe07.md) — Sets the view’s background to an insettable shape filled with the default background style.
- [`overlay(alignment:content:)`](view/overlay(alignment_content_)~83e003.md) — Layers the views that you specify in front of this view.
- [`overlay(_:ignoresSafeAreaEdges:)`](view/overlay(__ignoressafeareaedges_)~2774bb.md) — Layers the specified style in front of this view.
- [`overlay(_:in:fillStyle:)`](view/overlay(__in_fillstyle_)~44d427.md) — Layers a shape that you specify in front of this view.
- [`backgroundMaterial`](environmentvalues/backgroundmaterial.md) — The material underneath the current view.
- [`containerBackground(_:for:)`](view/containerbackground(__for_)~b8a35a.md) — Sets the container background of the enclosing container using a view.
- [`containerBackground(for:alignment:content:)`](view/containerbackground(for_alignment_content_)~5063ab.md) — Sets the container background of the enclosing container using a view.
