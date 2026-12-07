---
title: "transaction"
path: /documentation/swiftui/binding/transaction
url: https://developer.apple.com/documentation/swiftui/binding/transaction
kind: property
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# transaction

*Instance Property*

The binding’s transaction.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var transaction: Transaction
```

## Discussion

The transaction captures the information needed to update the view when the binding value changes.

## See Also

### Managing changes

- [`id`](id.md) — The stable identity of the entity associated with this instance, corresponding to the `id` of the binding’s wrapped value.
- [`animation(_:)`](animation(__)~c3b545.md) — Specifies an animation to perform when the binding value changes.
- [`transaction(_:)`](transaction(__)~a2bdfd.md) — Specifies a transaction for the binding.
