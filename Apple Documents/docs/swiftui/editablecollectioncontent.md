---
title: "EditableCollectionContent"
path: /documentation/swiftui/editablecollectioncontent
url: https://developer.apple.com/documentation/swiftui/editablecollectioncontent
kind: struct
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# EditableCollectionContent

*Structure*

An opaque wrapper view that adds editing capabilities to a row in a list.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct EditableCollectionContent<Content, Data>
```

## Overview

You don’t use this type directly. Instead SwiftUI creates this type on your behalf.

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`View`](view.md) — A type that represents part of your app’s user interface and provides modifiers that you use to configure views.

## See Also

### Editing a list

- [`moveDisabled(_:)`](view/movedisabled(__)~c16795.md) — Adds a condition for whether the view’s view hierarchy is movable.
- [`deleteDisabled(_:)`](view/deletedisabled(__)~b62880.md) — Adds a condition for whether the view’s view hierarchy is deletable.
- [`editMode`](environmentvalues/editmode.md) — An indication of whether the user can edit the contents of a view associated with this environment.
- [`EditMode`](editmode.md) — A mode that indicates whether the user can edit a view’s content.
- [`EditActions`](editactions.md) — A set of edit actions on a collection of data that a view can offer to a user.
- [`IndexedIdentifierCollection`](indexedidentifiercollection.md) — A collection wrapper that iterates over the indices and identifiers of a collection together.
