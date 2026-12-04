---
title: "init(keyPath:ascending:comparator:)"
path: /documentation/foundation/nssortdescriptor/init(keypath:ascending:comparator:)
url: https://developer.apple.com/documentation/foundation/nssortdescriptor/init(keypath:ascending:comparator:)
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(keyPath:ascending:comparator:)

*Initializer*

Creates a sort descriptor with a specified key path and ordering, and a comparator block.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init<Root, Value>(keyPath: KeyPath<Root, Value>, ascending: Bool, comparator cmptr: @escaping Comparator)
```

## Parameters

- `keyPath`: The key path to the property to compare.
- `ascending`: If `true`, the sort descriptor compares using the [`SortOrder.forward`](../sortorder/forward.md) sort order; otherwise, it uses [`SortOrder.reverse`](../sortorder/reverse.md).
- `cmptr`: A comparator block.

## See Also

### Creating a Sort Descriptor

- [`init(key:ascending:)`](init(key_ascending_)~14e8c8.md) — Creates a sort descriptor with a specified string key path and sort order.
- [`init(key:ascending:selector:)`](init(key_ascending_selector_)~b2cd15.md) — Creates a sort descriptor with a specified string key path, ordering, and comparison selector.
- [`init(keyPath:ascending:)`](init(keypath_ascending_)~25e2d4.md) — Creates a sort descriptor with a specified key path and ordering.
- [`init(key:ascending:comparator:)`](init(key_ascending_comparator_)~73141f.md) — Creates a sort descriptor with a specified string key path and ordering, and a comparator block.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates a sort descriptor by decoding from the coder you specify.
- [`init(_:)`](init(__)-7qf91~be3492.md) — Creates a sort descriptor using a sort descriptor you specify. *(deprecated)*
