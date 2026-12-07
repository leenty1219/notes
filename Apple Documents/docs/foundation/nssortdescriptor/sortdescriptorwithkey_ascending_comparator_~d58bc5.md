---
title: "sortDescriptorWithKey:ascending:comparator:"
path: /documentation/foundation/nssortdescriptor/sortdescriptorwithkey:ascending:comparator:
url: https://developer.apple.com/documentation/foundation/nssortdescriptor/sortdescriptorwithkey:ascending:comparator:
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sortDescriptorWithKey:ascending:comparator:

*Type Method*

Creates and returns a sort descriptor initialized with the specified key path and ordering, and a comparator block.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) sortDescriptorWithKey:(NSString *) key ascending:(BOOL) ascending comparator:(NSComparator) cmptr;
```

## Parameters

- `key`: The property for performing a comparison.

  For information about key paths, see [Key-Value Coding Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueCoding/index.html#//apple_ref/doc/uid/10000107i).
- `ascending`: [`true`](../../swift/true.md) if the receiver specifies sorting in ascending order; otherwise, [`false`](../../swift/false.md).
- `cmptr`: A comparator block.

## Return Value

A sort descriptor that initializes with the specified key, ordering, and comparator.

## See Also

### Creating a Sort Descriptor

- [`sortDescriptorWithKey:ascending:`](sortdescriptorwithkey_ascending_~f05c62.md) — Creates and returns a sort descriptor with the specified key path and ordering.
- [`init(key:ascending:)`](init(key_ascending_)~14e8c8.md) — Creates a sort descriptor with a specified string key path and sort order.
- [`sortDescriptorWithKey:ascending:selector:`](sortdescriptorwithkey_ascending_selector_~c76755.md) — Creates a sort descriptor with the specified key path, ordering, and comparison selector.
- [`init(key:ascending:selector:)`](init(key_ascending_selector_)~b2cd15.md) — Creates a sort descriptor with a specified string key path, ordering, and comparison selector.
- [`init(key:ascending:comparator:)`](init(key_ascending_comparator_)~73141f.md) — Creates a sort descriptor with a specified string key path and ordering, and a comparator block.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates a sort descriptor by decoding from the coder you specify.
