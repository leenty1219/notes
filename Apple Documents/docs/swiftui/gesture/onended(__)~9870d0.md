---
title: "onEnded(_:)"
path: /documentation/swiftui/gesture/onended(_:)
url: https://developer.apple.com/documentation/swiftui/gesture/onended(_:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# onEnded(_:)

*Instance Method*

Adds an action to perform when the gesture ends.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
nonisolated func onEnded(_ action: @escaping (Self.Value) -> Void) -> _EndedGesture<Self>
```

## Parameters

- `action`: The action to perform when this gesture ends. The `action` closure’s parameter contains the final value of the gesture.

## Return Value

A gesture that triggers `action` when the gesture ends.

## Mentioned in

- [Adding interactivity with gestures](../adding-interactivity-with-gestures.md)

## Discussion

> **Important**
>
> The action is only performed if the gesture ends successfully. Use a `@GestureState` property to track state that is reset regardless of how the gesture ends.

## See Also

### Performing the gesture

- [`updating(_:body:)`](updating(__body_)~107fac.md) — Updates the provided gesture state property as the gesture’s value changes.
- [`onChanged(_:)`](onchanged(__)~80cdfb.md) — Adds an action to perform when the gesture’s value changes.
- [`Value`](value.md) — The type representing the gesture’s value.
