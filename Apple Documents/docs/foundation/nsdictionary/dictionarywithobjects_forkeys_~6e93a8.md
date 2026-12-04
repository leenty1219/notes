---
title: "dictionaryWithObjects:forKeys:"
path: /documentation/foundation/nsdictionary/dictionarywithobjects:forkeys:
url: https://developer.apple.com/documentation/foundation/nsdictionary/dictionarywithobjects:forkeys:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dictionaryWithObjects:forKeys:

*Type Method*

Creates a dictionary containing entries constructed from the contents of an array of keys and an array of values.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) dictionaryWithObjects:(NSArray<id> *) objects forKeys:(NSArray<id<NSCopying>> *) keys;
```

## Parameters

- `objects`: An array containing the values for the new dictionary.
- `keys`: An array containing the keys for the new dictionary. Each key is copied (using [`copy(with:)`](../nscopying/copy(with_)~ded7d4.md); keys must conform to the `NSCopying` protocol), and the copy is added to the dictionary.

## Return Value

A new dictionary containing entries constructed from the contents of `objects` and `keys`.

## Discussion

This method steps through the `objects` and `keys` arrays, creating entries in the new dictionary as it goes. An `NSInvalidArgumentException` is raised if objects and keys don’t have the same number of elements.

## See Also

### Creating a Dictionary from Objects and Keys

- [`dictionaryWithObjects:forKeys:count:`](dictionarywithobjects_forkeys_count_~f3760c.md) — Creates a dictionary containing a specified number of objects from a C array.
- [`init(objects:forKeys:)`](init(objects_forkeys_)~32f631.md) — Initializes a newly allocated dictionary with key-value pairs constructed from the provided arrays of keys and objects.
- [`init(objects:forKeys:count:)`](init(objects_forkeys_count_)~829050.md) — Initializes a newly allocated dictionary with the specified number of key-value pairs constructed from the provided C arrays of keys and objects.
- [`dictionaryWithObjectsAndKeys:`](dictionarywithobjectsandkeys_~f114cd.md) — Creates a dictionary containing entries constructed from the specified set of values and keys.
- [`initWithObjectsAndKeys:`](initwithobjectsandkeys_~f504b5.md) — Initializes a newly allocated dictionary with entries constructed from the specified set of values and keys.
- [`init(object:forKey:)`](init(object_forkey_)~935c27.md) — Creates a dictionary containing a given key and value.
