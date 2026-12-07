---
title: "callAsFunction(value:)"
path: /documentation/swiftui/dismisswindowaction/callasfunction(value:)
url: https://developer.apple.com/documentation/swiftui/dismisswindowaction/callasfunction(value:)
kind: method
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# callAsFunction(value:)

*Instance Method*

Dismisses the window defined by the window group that is presenting the specified value type.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
@MainActor @preconcurrency func callAsFunction<D>(value: D) where D : Decodable, D : Encodable, D : Hashable
```

## Parameters

- `value`: The value which is currently presented.

## Discussion

If multiple windows match the provided value, then they all will be dismissed. For dismissing a specific window in a specific group, use `dismissWindow(id:value:)`.

Don’t call this method directly. SwiftUI calls it when you call the [`dismissWindow`](../environmentvalues/dismisswindow.md) action with an identifier and a value:

```swift
dismissWindow(value: message.id)
```

For information about how Swift uses the `callAsFunction()` method to simplify call site syntax, see [Methods with Special Names](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/declarations#Methods-with-Special-Names) in *The Swift Programming Language*.

## See Also

### Calling the action

- [`callAsFunction()`](callasfunction().md) — Dismisses the current window.
- [`callAsFunction(id:)`](callasfunction(id_)~8f5656.md) — Dismisses the window that’s associated with the specified identifier.
- [`callAsFunction(id:value:)`](callasfunction(id_value_)~1aed29.md) — Dismisses the window defined by the window group that is presenting the specified value type and that’s associated with the specified identifier.
