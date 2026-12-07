---
title: "callAsFunction()"
path: /documentation/swiftui/dismisswindowaction/callasfunction()
url: https://developer.apple.com/documentation/swiftui/dismisswindowaction/callasfunction()
kind: method
module: SwiftUI
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+"
---

# callAsFunction()

*Instance Method*

Dismisses the current window.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, visionOS 1.0+

```swift
@MainActor @preconcurrency func callAsFunction()
```

## Discussion

Don’t call this method directly. SwiftUI calls it when you call the [`dismissWindow`](../environmentvalues/dismisswindow.md) action:

```swift
dismissWindow()
```

For information about how Swift uses the `callAsFunction()` method to simplify call site syntax, see [Methods with Special Names](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/declarations#Methods-with-Special-Names) in *The Swift Programming Language*.

## See Also

### Calling the action

- [`callAsFunction(id:)`](callasfunction(id_)~8f5656.md) — Dismisses the window that’s associated with the specified identifier.
- [`callAsFunction(id:value:)`](callasfunction(id_value_)~1aed29.md) — Dismisses the window defined by the window group that is presenting the specified value type and that’s associated with the specified identifier.
- [`callAsFunction(value:)`](callasfunction(value_)~7ce039.md) — Dismisses the window defined by the window group that is presenting the specified value type.
