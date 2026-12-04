---
title: "init(initialValue:reset:)"
path: /documentation/swiftui/gesturestate/init(initialvalue:reset:)
url: https://developer.apple.com/documentation/swiftui/gesturestate/init(initialvalue:reset:)
kind: init
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(initialValue:reset:)

*Initializer*

Creates a view state that’s derived from a gesture with an initial state value and a closure that provides a transaction to reset it.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
@export(implementation) init(initialValue: Value, reset: @escaping (Value, inout Transaction) -> Void)
```

## Parameters

- `initialValue`: An initial state value.
- `reset`: A closure that provides a [`Transaction`](../transaction.md).

## See Also

### Creating a gesture state

- [`init(initialValue:)`](init(initialvalue_)~30cbf4.md) — Creates a view state that’s derived from a gesture with an initial value.
- [`init(initialValue:resetTransaction:)`](init(initialvalue_resettransaction_)~8e3291.md) — Creates a view state that’s derived from a gesture with an initial state value and a transaction to reset it.
- [`init(reset:)`](init(reset_)~ae5e2a.md) — Creates a view state that’s derived from a gesture with a closure that provides a transaction to reset it.
- [`init(resetTransaction:)`](init(resettransaction_)~f4c65b.md) — Creates a view state that’s derived from a gesture with a transaction to reset it.
- [`init(wrappedValue:)`](init(wrappedvalue_)~f7c22f.md) — Creates a view state that’s derived from a gesture.
- [`init(wrappedValue:reset:)`](init(wrappedvalue_reset_)~0eece5.md) — Creates a view state that’s derived from a gesture with a wrapped state value and a closure that provides a transaction to reset it.
- [`init(wrappedValue:resetTransaction:)`](init(wrappedvalue_resettransaction_)~4e0fbc.md) — Creates a view state that’s derived from a gesture with a wrapped state value and a transaction to reset it.
