---
title: "CALayerDelegate"
path: /documentation/quartzcore/calayerdelegate
url: https://developer.apple.com/documentation/quartzcore/calayerdelegate
kind: protocol
module: Core Animation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# CALayerDelegate

*Protocol*

Methods your app can implement to respond to layer-related events.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
protocol CALayerDelegate : NSObjectProtocol
```

## Overview

You can implement the methods of this protocol to provide the layer’s content, handle the layout of sublayers, and provide custom animation actions to perform. The object that implements this protocol must be assigned to the [`delegate`](calayer/delegate.md) property of the layer object.

## Topics

### Providing the Layer’s Content

- [`display(_:)`](calayerdelegate/display(__)~e12f83.md) — Tells the delegate to implement the display process.
- [`draw(_:in:)`](calayerdelegate/draw(__in_)~38d64b.md) — Tells the delegate to implement the display process using the layer’s context.
- [`layerWillDraw(_:)`](calayerdelegate/layerwilldraw(__)~68e26b.md) — Notifies the delegate of an imminent draw.

### Laying Out Sublayers

- [`layoutSublayers(of:)`](calayerdelegate/layoutsublayers(of_)~597f73.md) — Tells the delegate a layer’s bounds have changed.

### Providing a Layer’s Actions

- [`action(for:forKey:)`](calayerdelegate/action(for_forkey_)~8d1bf2.md) — Returns the default action of the [`action(forKey:)`](calayer/action(forkey_)~5dd0da.md) method.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Layer Basics

- [`CALayer`](calayer.md) — An object that manages image-based content and allows you to perform animations on that content.
- [`CAConstraint`](caconstraint.md) — A representation of a single layout constraint between two layers.
- [`CALayoutManager`](calayoutmanager.md) — Methods that allow an object to manage the layout of a layer and its sublayers.
- [`CAConstraintLayoutManager`](caconstraintlayoutmanager.md) — An object that provides a constraint-based layout manager.
- [`CAAction`](caaction.md) — An interface that allows instances to respond to actions triggered by a Core Animation layer change.
