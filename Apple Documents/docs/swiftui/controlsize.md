---
title: "ControlSize"
path: /documentation/swiftui/controlsize
url: https://developer.apple.com/documentation/swiftui/controlsize
kind: enum
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 10.15+, tvOS 15.0+, visionOS 1.0+, watchOS 9.0+"
---

# ControlSize

*Enumeration*

The size classes, like regular or small, that you can apply to controls within a view.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 10.15+, tvOS 15.0+, visionOS 1.0+, watchOS 9.0+

```swift
enum ControlSize
```

## Topics

### Getting control sizes

- [`ControlSize.mini`](controlsize/mini.md) — A control version that is minimally sized.
- [`ControlSize.small`](controlsize/small.md) — A control version that is proportionally smaller size for space-constrained views.
- [`ControlSize.regular`](controlsize/regular.md) — A control version that is the default size.
- [`ControlSize.large`](controlsize/large.md) — A control version that is prominently sized.
- [`ControlSize.extraLarge`](controlsize/extralarge.md) — A control version that is substantially sized. The largest control size. Resolves to [`ControlSize.large`](controlsize/large.md) on platforms other than visionOS.

### Initializers

- [`init(_:)`](controlsize/init(__)~00a2b9.md) — Creates a control size from its NSControl.ControlSize equivalent.

## Relationships

### Conforms To

- [`CaseIterable`](../swift/caseiterable.md) — A type that provides a collection of all of its values.
- [`Comparable`](../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Sizing controls

- [`controlSize(_:)`](view/controlsize(__)~963d33.md) — Sets the size for controls within this view.
- [`controlSize`](environmentvalues/controlsize.md) — The size to apply to controls within a view.
