---
title: "animation(_:)"
path: /documentation/swiftui/binding/animation(_:)
url: https://developer.apple.com/documentation/swiftui/binding/animation(_:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# animation(_:)

*Instance Method*

Specifies an animation to perform when the binding value changes.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func animation(_ animation: Animation? = .default) -> Binding<Value>
```

## Parameters

- `animation`: An animation sequence performed when the binding value changes.

## Return Value

A new binding.

## See Also

### Managing changes

- [`id`](id.md) — The stable identity of the entity associated with this instance, corresponding to the `id` of the binding’s wrapped value.
- [`transaction(_:)`](transaction(__)~a2bdfd.md) — Specifies a transaction for the binding.
- [`transaction`](transaction.md) — The binding’s transaction.
