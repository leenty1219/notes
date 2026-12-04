---
title: "ContentShapeKinds"
path: /documentation/swiftui/contentshapekinds
url: https://developer.apple.com/documentation/swiftui/contentshapekinds
kind: struct
module: SwiftUI
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# ContentShapeKinds

*Structure*

A kind for the content shape of a view.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct ContentShapeKinds
```

## Overview

The kind is used by the system to influence various effects, hit-testing, and more.

## Topics

### Getting shape kinds

- [`interaction`](contentshapekinds/interaction.md) — The kind for hit-testing and accessibility.
- [`dragPreview`](contentshapekinds/dragpreview.md) — The kind for drag and drop previews.
- [`contextMenuPreview`](contentshapekinds/contextmenupreview.md) — The kind for context menu previews.
- [`focusEffect`](contentshapekinds/focuseffect.md) — The kind for the focus effect.
- [`hoverEffect`](contentshapekinds/hovereffect.md) — The kind for hover effects.
- [`accessibility`](contentshapekinds/accessibility.md) — The kind for accessibility visuals and sorting.

### Creating a set of options

- [`init(rawValue:)`](contentshapekinds/init(rawvalue_)~856649.md) — Creates a content shape kind.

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

### Controlling hit testing

- [`allowsTightening(_:)`](view/allowstightening(__)~a53be4.md) — Sets whether text in this view can compress the space between characters when necessary to fit text in a line.
- [`contentShape(_:eoFill:)`](view/contentshape(__eofill_)~11d9e5.md) — Defines the content shape for hit testing.
- [`contentShape(_:_:eoFill:)`](view/contentshape(____eofill_)~b33d56.md) — Sets the content shape for this view.
