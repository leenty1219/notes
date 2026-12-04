---
title: "transaction(_:)"
path: /documentation/swiftui/binding/transaction(_:)
url: https://developer.apple.com/documentation/swiftui/binding/transaction(_:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# transaction(_:)

*Instance Method*

Specifies a transaction for the binding.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func transaction(_ transaction: Transaction) -> Binding<Value>
```

## Parameters

- `transaction`: An instance of a [`Transaction`](../transaction.md).

## Return Value

A new binding.

## See Also

### Managing changes

- [`id`](id.md) — The stable identity of the entity associated with this instance, corresponding to the `id` of the binding’s wrapped value.
- [`animation(_:)`](animation(__)~c3b545.md) — Specifies an animation to perform when the binding value changes.
- [`transaction`](transaction.md) — The binding’s transaction.
