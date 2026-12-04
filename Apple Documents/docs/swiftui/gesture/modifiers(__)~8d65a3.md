---
title: "modifiers(_:)"
path: /documentation/swiftui/gesture/modifiers(_:)
url: https://developer.apple.com/documentation/swiftui/gesture/modifiers(_:)
kind: method
module: SwiftUI
platforms: "macOS 10.15+"
---

# modifiers(_:)

*Instance Method*

Combines a gesture with keyboard modifiers.

**Availability:** macOS 10.15+

```swift
@MainActor @preconcurrency func modifiers(_ modifiers: EventModifiers) -> _ModifiersGesture<Self>
```

## Parameters

- `modifiers`: A set of flags that correspond to the modifier keys that the user needs to hold down.

## Return Value

A new gesture that combines a gesture with keyboard modifiers.

## Discussion

The gesture receives updates while the user presses the modifier keys that correspond to the given modifiers option set.
