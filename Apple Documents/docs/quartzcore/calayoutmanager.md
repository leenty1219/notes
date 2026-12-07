---
title: "CALayoutManager"
path: /documentation/quartzcore/calayoutmanager
url: https://developer.apple.com/documentation/quartzcore/calayoutmanager
kind: protocol
module: Core Animation
platforms: "Mac Catalyst 13.1+, macOS"
---

# CALayoutManager

*Protocol*

Methods that allow an object to manage the layout of a layer and its sublayers.

**Availability:** Mac Catalyst 13.1+, macOS

```swift
protocol CALayoutManager : NSObjectProtocol
```

## Topics

### Managing Layout

- [`invalidateLayout(of:)`](calayoutmanager/invalidatelayout(of_)~2e1430.md) — Invalidates the layout of a layer so it knows to refresh its content on the next frame.
- [`layoutSublayers(of:)`](calayoutmanager/layoutsublayers(of_)~597f73.md) — Override to customize layout of sublayers whenever the layer needs redrawing.
- [`preferredSize(of:)`](calayoutmanager/preferredsize(of_)~c897e9.md) — Override to customize layer size.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

### Conforming Types

- [`CAConstraintLayoutManager`](caconstraintlayoutmanager.md) — An object that provides a constraint-based layout manager.

## See Also

### Layer Basics

- [`CALayer`](calayer.md) — An object that manages image-based content and allows you to perform animations on that content.
- [`CALayerDelegate`](calayerdelegate.md) — Methods your app can implement to respond to layer-related events.
- [`CAConstraint`](caconstraint.md) — A representation of a single layout constraint between two layers.
- [`CAConstraintLayoutManager`](caconstraintlayoutmanager.md) — An object that provides a constraint-based layout manager.
- [`CAAction`](caaction.md) — An interface that allows instances to respond to actions triggered by a Core Animation layer change.
