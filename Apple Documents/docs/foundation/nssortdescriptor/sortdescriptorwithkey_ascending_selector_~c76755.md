---
title: "sortDescriptorWithKey:ascending:selector:"
path: /documentation/foundation/nssortdescriptor/sortdescriptorwithkey:ascending:selector:
url: https://developer.apple.com/documentation/foundation/nssortdescriptor/sortdescriptorwithkey:ascending:selector:
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sortDescriptorWithKey:ascending:selector:

*Type Method*

Creates a sort descriptor with the specified key path, ordering, and comparison selector.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) sortDescriptorWithKey:(NSString *) key ascending:(BOOL) ascending selector:(SEL) selector;
```

## Parameters

- `key`: The key path for performing a comparison.

  For information about key paths, see [Key-Value Coding Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/KeyValueCoding/index.html#//apple_ref/doc/uid/10000107i).
- `ascending`: [`true`](../../swift/true.md) if the receiver specifies sorting in ascending order; otherwise, [`false`](../../swift/false.md).
- `selector`: The method to use when comparing the properties of objects, for example [`localizedStandardCompare(_:)`](../nsstring/localizedstandardcompare(__)~64c562.md). The selector must specify a method implemented by the value of the property identified by the key path. The selector used for the comparison is passed a single parameter, the object to compare against, and it returns the appropriate [`ComparisonResult`](../comparisonresult.md) constant.

## Return Value

A sort descriptor that initializes with the specified key path, sort order, and comparison selector.

## See Also

### Creating a Sort Descriptor

- [`sortDescriptorWithKey:ascending:`](sortdescriptorwithkey_ascending_~f05c62.md) — Creates and returns a sort descriptor with the specified key path and ordering.
- [`init(key:ascending:)`](init(key_ascending_)~14e8c8.md) — Creates a sort descriptor with a specified string key path and sort order.
- [`init(key:ascending:selector:)`](init(key_ascending_selector_)~b2cd15.md) — Creates a sort descriptor with a specified string key path, ordering, and comparison selector.
- [`sortDescriptorWithKey:ascending:comparator:`](sortdescriptorwithkey_ascending_comparator_~d58bc5.md) — Creates and returns a sort descriptor initialized with the specified key path and ordering, and a comparator block.
- [`init(key:ascending:comparator:)`](init(key_ascending_comparator_)~73141f.md) — Creates a sort descriptor with a specified string key path and ordering, and a comparator block.
- [`init(coder:)`](init(coder_)~4dd5ba.md) — Creates a sort descriptor by decoding from the coder you specify.
