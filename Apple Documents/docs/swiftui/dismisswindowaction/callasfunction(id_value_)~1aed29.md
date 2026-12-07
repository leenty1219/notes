---
title: "callAsFunction(id:value:)"
path: /documentation/swiftui/dismisswindowaction/callasfunction(id:value:)
url: https://developer.apple.com/documentation/swiftui/dismisswindowaction/callasfunction(id:value:)
kind: method
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# callAsFunction(id:value:)

*Instance Method*

Dismisses the window defined by the window group that is presenting the specified value type and that’s associated with the specified identifier.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
@MainActor @preconcurrency func callAsFunction<D>(id: String, value: D) where D : Decodable, D : Encodable, D : Hashable
```

## Parameters

- `id`: The identifier of the scene to dismiss.
- `value`: The value which is currently presented.

## Discussion

Don’t call this method directly. SwiftUI calls it when you call the [`dismissWindow`](../environmentvalues/dismisswindow.md) action with an identifier and a value:

```swift
dismissWindow(id: "message", value: message.id)
```

For information about how Swift uses the `callAsFunction()` method to simplify call site syntax, see [Methods with Special Names](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/declarations#Methods-with-Special-Names) in *The Swift Programming Language*.

## See Also

### Calling the action

- [`callAsFunction()`](callasfunction().md) — Dismisses the current window.
- [`callAsFunction(id:)`](callasfunction(id_)~8f5656.md) — Dismisses the window that’s associated with the specified identifier.
- [`callAsFunction(value:)`](callasfunction(value_)~7ce039.md) — Dismisses the window defined by the window group that is presenting the specified value type.
