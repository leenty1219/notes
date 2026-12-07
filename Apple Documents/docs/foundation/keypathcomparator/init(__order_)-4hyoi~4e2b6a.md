---
title: "init(_:order:)"
path: /documentation/foundation/keypathcomparator/init(_:order:)-4hyoi
url: https://developer.apple.com/documentation/foundation/keypathcomparator/init(_:order:)-4hyoi
kind: init
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# init(_:order:)

*Initializer*

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
init<Value>(_ keyPath: any KeyPath<Compared, Value?> & Sendable, order: SortOrder = .forward) where Value : Comparable
```

## See Also

### Initializers

- [`init(_:comparator:)`](init(__comparator_)-8b13q~dcc69d.md)
- [`init(_:comparator:)`](init(__comparator_)-284rt~081f77.md)
- [`init(_:comparator:order:)`](init(__comparator_order_)-749jk~8362a4.md)
- [`init(_:comparator:order:)`](init(__comparator_order_)-3gjxd~40cd7c.md)
- [`init(_:order:)`](init(__order_)-6r8gw~53efa1.md)
