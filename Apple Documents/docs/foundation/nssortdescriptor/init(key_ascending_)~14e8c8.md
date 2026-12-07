---
title: "init(key:ascending:)"
path: /documentation/foundation/nssortdescriptor/init(key:ascending:)
url: https://developer.apple.com/documentation/foundation/nssortdescriptor/init(key:ascending:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(key:ascending:)

*Initializer*

Creates a sort descriptor with a specified string key path and sort order.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(key: String?, ascending: Bool)
```

## Parameters

- `key`: The key path for performing a comparison.

  For information about key paths, see [Key-Value Coding Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueCoding/index.html#//apple_ref/doc/uid/10000107i).
- `ascending`: [`true`](../../swift/true.md) if the receiver specifies sorting in ascending order; otherwise, [`false`](../../swift/false.md).

## Return Value

A sort descriptor that initializes with the specified key path and sort order, and the default comparison selector ([compare](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Reference/CIKernelLangRef/ci_gslang_ext.html#//apple_ref/doc/uid/TP40004397-CH206-BCIECEBI)).

## See Also

### Creating a Sort Descriptor

- [`init(key:ascending:selector:)`](init(key_ascending_selector_)~b2cd15.md) — Creates a sort descriptor with a specified string key path, ordering, and comparison selector.
- [`init(keyPath:ascending:)`](init(keypath_ascending_)~25e2d4.md) — Creates a sort descriptor with a specified key path and ordering.
- [`init(key:ascending:comparator:)`](init(key_ascending_comparator_)~73141f.md) — Creates a sort descriptor with a specified string key path and ordering, and a comparator block.
- [`init(keyPath:ascending:comparator:)`](init(keypath_ascending_comparator_)~461bbb.md) — Creates a sort descriptor with a specified key path and ordering, and a comparator block.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates a sort descriptor by decoding from the coder you specify.
- [`init(_:)`](init(__)-7qf91~be3492.md) — Creates a sort descriptor using a sort descriptor you specify. *(deprecated)*
