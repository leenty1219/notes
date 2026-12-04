---
title: "AnyView"
path: /documentation/swiftui/anyview
url: https://developer.apple.com/documentation/swiftui/anyview
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# AnyView

*Structure*

A type-erased view.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen nonisolated struct AnyView
```

## Overview

An `AnyView` allows changing the type of view used in a given view hierarchy. Whenever the type of view used with an `AnyView` changes, the old hierarchy is destroyed and a new hierarchy is created for the new type.

## Topics

### Creating a view

- [`init(_:)`](anyview/init(__)~00a2b9.md) — Create an instance that type-erases `view`.
- [`init(erasing:)`](anyview/init(erasing_)~b8d4b1.md)

## Relationships

### Conforms To

- [`View`](view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Supporting view types

- [`EmptyView`](emptyview.md) — A view that doesn’t contain any content.
- [`EquatableView`](equatableview.md) — A view type that compares itself against its previous value and prevents its child updating if its new value is the same as its old value.
- [`SubscriptionView`](subscriptionview.md) — A view that subscribes to a publisher with an action.
- [`TupleView`](tupleview.md) — A View created from a swift tuple of View values.
