---
title: "sortDescriptorWithKey:ascending:"
path: /documentation/foundation/nssortdescriptor/sortdescriptorwithkey:ascending:
url: https://developer.apple.com/documentation/foundation/nssortdescriptor/sortdescriptorwithkey:ascending:
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sortDescriptorWithKey:ascending:

*Type Method*

Creates and returns a sort descriptor with the specified key path and ordering.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) sortDescriptorWithKey:(NSString *) key ascending:(BOOL) ascending;
```

## Parameters

- `key`: The key path to use when performing a comparison.

  For information about key paths, see [Key-Value Coding Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueCoding/index.html#//apple_ref/doc/uid/10000107i).
- `ascending`: [`true`](../../swift/true.md) if the receiver specifies sorting in ascending order, otherwise [`false`](../../swift/false.md).

## Return Value

A sort descriptor initialized with the specified key path and sort order, and the default comparison selector ([compare](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Reference/CIKernelLangRef/ci_gslang_ext.html#//apple_ref/doc/uid/TP40004397-CH206-BCIECEBI)).

## See Also

### Related Documentation

- [Sort Descriptor Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/SortDescriptors/SortDescriptors.html#//apple_ref/doc/uid/10000174i)

### Creating a Sort Descriptor

- [`init(key:ascending:)`](init(key_ascending_)~14e8c8.md) — Creates a sort descriptor with a specified string key path and sort order.
- [`sortDescriptorWithKey:ascending:selector:`](sortdescriptorwithkey_ascending_selector_~c76755.md) — Creates a sort descriptor with the specified key path, ordering, and comparison selector.
- [`init(key:ascending:selector:)`](init(key_ascending_selector_)~b2cd15.md) — Creates a sort descriptor with a specified string key path, ordering, and comparison selector.
- [`sortDescriptorWithKey:ascending:comparator:`](sortdescriptorwithkey_ascending_comparator_~d58bc5.md) — Creates and returns a sort descriptor initialized with the specified key path and ordering, and a comparator block.
- [`init(key:ascending:comparator:)`](init(key_ascending_comparator_)~73141f.md) — Creates a sort descriptor with a specified string key path and ordering, and a comparator block.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates a sort descriptor by decoding from the coder you specify.
