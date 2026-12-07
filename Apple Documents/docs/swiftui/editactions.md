---
title: "EditActions"
path: /documentation/swiftui/editactions
url: https://developer.apple.com/documentation/swiftui/editactions
kind: struct
module: SwiftUI
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# EditActions

*Structure*

A set of edit actions on a collection of data that a view can offer to a user.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct EditActions<Data>
```

## Topics

### Getting edit operations

- [`all`](editactions/all-45m4m.md) — All the edit actions available on this collection.
- [`all`](editactions/all-4dctm.md) — All the edit actions available on this collection.
- [`all`](editactions/all-4uyun.md) — All the edit actions available on this collection.
- [`all`](editactions/all-6ryvk.md) — All the edit actions available on this collection.
- [`delete`](editactions/delete.md) — An edit action that allows the user to delete one or more elements of a collection.
- [`move`](editactions/move.md) — An edit action that allows the user to move elements of a collection.

### Creating an edit operation

- [`init(rawValue:)`](editactions/init(rawvalue_)~856649.md) — Creates a new set from a raw value.
- [`rawValue`](editactions/rawvalue.md) — The raw value.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Editing a list

- [`moveDisabled(_:)`](view/movedisabled(__)~c16795.md) — Adds a condition for whether the view’s view hierarchy is movable.
- [`deleteDisabled(_:)`](view/deletedisabled(__)~b62880.md) — Adds a condition for whether the view’s view hierarchy is deletable.
- [`editMode`](environmentvalues/editmode.md) — An indication of whether the user can edit the contents of a view associated with this environment.
- [`EditMode`](editmode.md) — A mode that indicates whether the user can edit a view’s content.
- [`EditableCollectionContent`](editablecollectioncontent.md) — An opaque wrapper view that adds editing capabilities to a row in a list.
- [`IndexedIdentifierCollection`](indexedidentifiercollection.md) — A collection wrapper that iterates over the indices and identifiers of a collection together.
