---
title: "EquatableView"
path: /documentation/swiftui/equatableview
url: https://developer.apple.com/documentation/swiftui/equatableview
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# EquatableView

*Structure*

A view type that compares itself against its previous value and prevents its child updating if its new value is the same as its old value.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen nonisolated struct EquatableView<Content> where Content : Equatable, Content : View
```

## Topics

### Creating an equatable view

- [`init(content:)`](equatableview/init(content_)~f6279a.md)
- [`content`](equatableview/content.md)

## Relationships

### Conforms To

- [`View`](view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Supporting view types

- [`AnyView`](anyview.md) — A type-erased view.
- [`EmptyView`](emptyview.md) — A view that doesn’t contain any content.
- [`SubscriptionView`](subscriptionview.md) — A view that subscribes to a publisher with an action.
- [`TupleView`](tupleview.md) — A View created from a swift tuple of View values.
