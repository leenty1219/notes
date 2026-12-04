---
title: "init(_:)"
path: /documentation/foundation/nssortdescriptor/init(_:)-7qf91
url: https://developer.apple.com/documentation/foundation/nssortdescriptor/init(_:)-7qf91
kind: init
module: Foundation
platforms: "iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+, watchOS 8.0+ (deprecated 10.0)"
---

# init(_:)

*Initializer*

Creates a sort descriptor using a sort descriptor you specify.

**Availability:** iOS 15.0+ (deprecated 17.0), iPadOS 15.0+ (deprecated 17.0), Mac Catalyst 15.0+ (deprecated 17.0), macOS 12.0+ (deprecated 14.0), tvOS 15.0+ (deprecated 17.0), visionOS 1.0+, watchOS 8.0+ (deprecated 10.0)

```swift
convenience init<Compared>(_ sortDescriptor: SortDescriptor<Compared>)
```

## Parameters

- `sortDescriptor`: A sort descriptor.

## See Also

### Creating a Sort Descriptor

- [`init(key:ascending:)`](init(key_ascending_)~14e8c8.md) — Creates a sort descriptor with a specified string key path and sort order.
- [`init(key:ascending:selector:)`](init(key_ascending_selector_)~b2cd15.md) — Creates a sort descriptor with a specified string key path, ordering, and comparison selector.
- [`init(keyPath:ascending:)`](init(keypath_ascending_)~25e2d4.md) — Creates a sort descriptor with a specified key path and ordering.
- [`init(key:ascending:comparator:)`](init(key_ascending_comparator_)~73141f.md) — Creates a sort descriptor with a specified string key path and ordering, and a comparator block.
- [`init(keyPath:ascending:comparator:)`](init(keypath_ascending_comparator_)~461bbb.md) — Creates a sort descriptor with a specified key path and ordering, and a comparator block.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates a sort descriptor by decoding from the coder you specify.
