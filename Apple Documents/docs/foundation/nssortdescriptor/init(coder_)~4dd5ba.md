---
title: "init(coder:)"
path: /documentation/foundation/nssortdescriptor/init(coder:)
url: https://developer.apple.com/documentation/foundation/nssortdescriptor/init(coder:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(coder:)

*Initializer*

Creates a sort descriptor by decoding from the coder you specify.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(coder: NSCoder)
```

## Parameters

- `coder`: The coder to read data from.

## See Also

### Creating a Sort Descriptor

- [`init(key:ascending:)`](init(key_ascending_)~14e8c8.md) — Creates a sort descriptor with a specified string key path and sort order.
- [`init(key:ascending:selector:)`](init(key_ascending_selector_)~b2cd15.md) — Creates a sort descriptor with a specified string key path, ordering, and comparison selector.
- [`init(keyPath:ascending:)`](init(keypath_ascending_)~25e2d4.md) — Creates a sort descriptor with a specified key path and ordering.
- [`init(key:ascending:comparator:)`](init(key_ascending_comparator_)~73141f.md) — Creates a sort descriptor with a specified string key path and ordering, and a comparator block.
- [`init(keyPath:ascending:comparator:)`](init(keypath_ascending_comparator_)~461bbb.md) — Creates a sort descriptor with a specified key path and ordering, and a comparator block.
- [`init(_:)`](init(__)-7qf91~be3492.md) — Creates a sort descriptor using a sort descriptor you specify. *(deprecated)*
