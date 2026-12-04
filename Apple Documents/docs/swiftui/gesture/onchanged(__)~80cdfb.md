---
title: "onChanged(_:)"
path: /documentation/swiftui/gesture/onchanged(_:)
url: https://developer.apple.com/documentation/swiftui/gesture/onchanged(_:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# onChanged(_:)

*Instance Method*

Adds an action to perform when the gesture’s value changes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
nonisolated func onChanged(_ action: @escaping (Self.Value) -> Void) -> _ChangedGesture<Self>
```

## Parameters

- `action`: The action to perform when this gesture’s value changes. The `action` closure’s parameter contains the gesture’s new value.

## Return Value

A gesture that triggers `action` when this gesture’s value changes.

## Mentioned in

- [Adding interactivity with gestures](../adding-interactivity-with-gestures.md)

## See Also

### Performing the gesture

- [`updating(_:body:)`](updating(__body_)~107fac.md) — Updates the provided gesture state property as the gesture’s value changes.
- [`onEnded(_:)`](onended(__)~9870d0.md) — Adds an action to perform when the gesture ends.
- [`Value`](value.md) — The type representing the gesture’s value.
