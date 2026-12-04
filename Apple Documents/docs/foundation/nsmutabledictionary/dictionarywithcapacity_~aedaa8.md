---
title: "dictionaryWithCapacity:"
path: /documentation/foundation/nsmutabledictionary/dictionarywithcapacity:
url: https://developer.apple.com/documentation/foundation/nsmutabledictionary/dictionarywithcapacity:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dictionaryWithCapacity:

*Type Method*

Creates and returns a mutable dictionary, initially giving it enough allocated memory to hold a given number of entries.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) dictionaryWithCapacity:(NSUInteger) numItems;
```

## Parameters

- `numItems`: The initial capacity of the new dictionary.

## Return Value

A new mutable dictionary with enough allocated memory to hold `numItems` entries.

## Discussion

Mutable dictionaries allocate additional memory as needed, so `numItems` simply establishes the object’s initial capacity.

## See Also

### Related Documentation

- [`dictionary`](../nsdictionary/dictionary.md) — Creates an empty dictionary.
- [`dictionaryWithObjectsAndKeys:`](../nsdictionary/dictionarywithobjectsandkeys_~f114cd.md) — Creates a dictionary containing entries constructed from the specified set of values and keys.
- [`dictionaryWithObjects:forKeys:`](../nsdictionary/dictionarywithobjects_forkeys_~6e93a8.md) — Creates a dictionary containing entries constructed from the contents of an array of keys and an array of values.
- [Collections Programming Topics](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Collections/Collections.html#//apple_ref/doc/uid/10000034i)
- [`init(object:forKey:)`](../nsdictionary/init(object_forkey_)~935c27.md) — Creates a dictionary containing a given key and value.
- [`dictionaryWithContentsOfFile:`](../nsdictionary/dictionarywithcontentsoffile_~6f4b19.md) — Creates a dictionary using the keys and values found in a file specified by a given path. *(deprecated)*
- [`dictionaryWithObjects:forKeys:count:`](../nsdictionary/dictionarywithobjects_forkeys_count_~f3760c.md) — Creates a dictionary containing a specified number of objects from a C array.

### Creating and Initializing a Mutable Dictionary

- [`init(capacity:)`](init(capacity_)~5a10cc.md) — Initializes a newly allocated mutable dictionary, allocating enough memory to hold `numItems` entries.
- [`init()`](init().md) — Initializes a newly allocated mutable dictionary.
- [`init(sharedKeySet:)`](init(sharedkeyset_)~6be4a4.md) — Creates a mutable dictionary which is optimized for dealing with a known set of keys.
