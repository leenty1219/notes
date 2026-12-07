---
title: "ArrangementViewStyle"
path: /documentation/swiftui/arrangementviewstyle
url: https://developer.apple.com/documentation/swiftui/arrangementviewstyle
kind: protocol
module: SwiftUI
platforms: "iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+, macOS 27.1+, tvOS 27.1+, visionOS 27.1+, watchOS 27.1+"
---

# ArrangementViewStyle

*Protocol*

A style that indicates how an arrangement view lays out a primary and secondary view.

**Availability:** iOS 27.1+, iPadOS 27.1+, Mac Catalyst 27.1+, macOS 27.1+, tvOS 27.1+, visionOS 27.1+, watchOS 27.1+

```swift
@MainActor @preconcurrency protocol ArrangementViewStyle
```

## Overview

Set an arrangement view style with the [`arrangementViewStyle(_:)`](view/arrangementviewstyle(__)~4edf44.md) view modifier on an [`ArrangementView`](arrangementview.md), as the following example shows:

```swift
ArrangementView {
    PlayerControls()
} secondary: {
    VideoPlayer()
}
.arrangementViewStyle(.overlay) 
```

## Topics

### Getting arrangement view styles

- [`automatic`](arrangementviewstyle/automatic.md) — The default arrangement view style.
- [`AutomaticArrangementViewStyle`](automaticarrangementviewstyle.md) — The default arrangement view style.
- [`overlay`](arrangementviewstyle/overlay.md) — A style that layers the primary view over the secondary view, or places the views side by side on a folded display.
- [`OverlayArrangementViewStyle`](overlayarrangementviewstyle.md) — A style that layers the primary view over the secondary view, or places the views side by side on a folded display.
- [`split`](arrangementviewstyle/split.md) — An arrangement view style that places the primary and secondary views side by side along one or more axes.
- [`SplitArrangementViewStyle`](splitarrangementviewstyle.md) — An arrangement view style that places the primary and secondary views side by side along one or more axes.

### Creating a view using an arrangement view style

- [`makeBody(configuration:)`](arrangementviewstyle/makebody(configuration_)~f7928d.md) — Creates a view for the arrangement view style from the configuration.
- [`Body`](arrangementviewstyle/body.md)
- [`ArrangementViewStyle.Configuration`](arrangementviewstyle/configuration.md) — The configuration the style uses to create the arrangement view.

## Relationships

### Conforming Types

- [`AutomaticArrangementViewStyle`](automaticarrangementviewstyle.md) — The default arrangement view style.
- [`OverlayArrangementViewStyle`](overlayarrangementviewstyle.md) — A style that layers the primary view over the secondary view, or places the views side by side on a folded display.
- [`SplitArrangementViewStyle`](splitarrangementviewstyle.md) — An arrangement view style that places the primary and secondary views side by side along one or more axes.

## See Also

### Dynamically arranging a primary and secondary view

- [`ArrangementView`](arrangementview.md) — A view that dynamically lays out a primary and secondary view based on size class, orientation, and reserved regions.
- [`arrangementViewStyle(_:)`](view/arrangementviewstyle(__)~4edf44.md) — Sets the style for arrangement views within this view.
- [`overlayArrangementEdge(_:)`](view/overlayarrangementedge(__)~b7890c.md) — The horizontal edge a view in an overlay arrangement aligns to when the arrangement transitions to a landscape orientation.
- [`splitArrangementFixedLayoutSize(horizontal:vertical:)`](view/splitarrangementfixedlayoutsize(horizontal_vertical_)~66f46a.md) — Sets the preferred size constraint for a view in a split arrangement style to the ideal size of the view within its container.
- [`splitArrangementLayoutRatio(_:)`](view/splitarrangementlayoutratio(__)~12c376.md) — Sets the preferred size ratio for a view in a split style arrangement view.
- [`splitArrangementLayoutRatio(minHorizontal:idealHorizontal:maxHorizontal:minVertical:idealVertical:maxVertical:)`](view/splitarrangementlayoutratio(minhorizontal_idealhorizontal_maxhorizontal_minvertical_idealvertical_maxvertical_)~f46763.md) — Sets the size ratio for a view in a split style arrangement view.
- [`splitArrangementLayoutSize(minWidth:idealWidth:maxWidth:minHeight:idealHeight:maxHeight:)`](view/splitarrangementlayoutsize(minwidth_idealwidth_maxwidth_minheight_idealheight_maxheight_)~2ebe6f.md) — Sets the size constraints for a view in a split style arrangement view.
