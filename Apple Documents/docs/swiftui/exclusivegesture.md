---
title: "ExclusiveGesture"
path: /documentation/swiftui/exclusivegesture
url: https://developer.apple.com/documentation/swiftui/exclusivegesture
kind: struct
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# ExclusiveGesture

*Structure*

A gesture that consists of two gestures where only one of them can succeed.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@frozen nonisolated struct ExclusiveGesture<First, Second> where First : Gesture, Second : Gesture
```

## Overview

The `ExclusiveGesture` gives precedence to its first gesture.

## Topics

### Creating the gesture

- [`init(_:_:)`](exclusivegesture/init(____)~2e71c0.md) — Creates a gesture from two gestures where only one of them succeeds.
- [`first`](exclusivegesture/first.md) — The first of two gestures.
- [`second`](exclusivegesture/second.md) — The second of two gestures.

### Supporting types

- [`ExclusiveGesture.Value`](exclusivegesture/value.md) — The value of an exclusive gesture that indicates which of two gestures succeeded.

## Relationships

### Conforms To

- [`Gesture`](gesture.md) — An instance that matches a sequence of events to a gesture, and returns a stream of values for each of its states.

## See Also

### Combining gestures

- [Composing SwiftUI gestures](composing-swiftui-gestures.md) — Combine gestures to create complex interactions.
- [`simultaneousGesture(_:including:)`](view/simultaneousgesture(__including_)~2243e9.md) — Attaches a gesture to the view to process simultaneously with gestures defined by the view.
- [`simultaneousGesture(_:isEnabled:)`](view/simultaneousgesture(__isenabled_)~a60166.md) — Attaches a gesture to the view to process simultaneously with gestures defined by the view.
- [`simultaneousGesture(_:name:isEnabled:)`](view/simultaneousgesture(__name_isenabled_)~e24191.md) — Attaches a gesture to the view to process simultaneously with gestures defined by the view.
- [`SequenceGesture`](sequencegesture.md) — A gesture that’s a sequence of two gestures.
- [`SimultaneousGesture`](simultaneousgesture.md) — A gesture containing two gestures that can happen at the same time with neither of them preceding the other.
