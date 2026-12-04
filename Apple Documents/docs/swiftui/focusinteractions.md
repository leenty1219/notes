---
title: "FocusInteractions"
path: /documentation/swiftui/focusinteractions
url: https://developer.apple.com/documentation/swiftui/focusinteractions
kind: struct
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# FocusInteractions

*Structure*

Values describe different focus interactions that a view can support.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```swift
struct FocusInteractions
```

## Topics

### Creating the interaction types

- [`automatic`](focusinteractions/automatic.md) — The view supports whatever focus-driven interactions are commonly expected for interactive content on the current platform.
- [`activate`](focusinteractions/activate.md) — The view has a primary action that can be activated via focus gestures.
- [`edit`](focusinteractions/edit.md) — The view captures input from non-spatial sources like a keyboard or Digital Crown.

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

### Indicating that a view can receive focus

- [`focusable(_:)`](view/focusable(__)~643680.md) — Specifies if the view is focusable.
- [`focusable(_:interactions:)`](view/focusable(__interactions_)~3728b5.md) — Specifies if the view is focusable, and if so, what focus-driven interactions it supports.
