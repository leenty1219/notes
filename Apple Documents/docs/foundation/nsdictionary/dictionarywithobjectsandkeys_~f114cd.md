---
title: "dictionaryWithObjectsAndKeys:"
path: /documentation/foundation/nsdictionary/dictionarywithobjectsandkeys:
url: https://developer.apple.com/documentation/foundation/nsdictionary/dictionarywithobjectsandkeys:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dictionaryWithObjectsAndKeys:

*Type Method*

Creates a dictionary containing entries constructed from the specified set of values and keys.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) dictionaryWithObjectsAndKeys:(id) firstObject;
```

## Parameters

- `firstObject`: The first value to add to the new dictionary.

## Discussion

After passing `firstObj`, pass a null-terminated list of alternating values and keys as variadic arguments. If any key is `nil`, an [`invalidArgumentException`](../nsexceptionname/invalidargumentexception.md) is raised.

This method is similar to [`dictionaryWithObjects:forKeys:`](dictionarywithobjects_forkeys_~6e93a8.md), differing only in the way key-value pairs are specified.

For example:

```objc
NSDictionary *dict = [NSDictionary dictionaryWithObjectsAndKeys:
    @"value1", @"key1", @"value2", @"key2", nil];
```

## See Also

### Creating a Dictionary from Objects and Keys

- [`dictionaryWithObjects:forKeys:`](dictionarywithobjects_forkeys_~6e93a8.md) — Creates a dictionary containing entries constructed from the contents of an array of keys and an array of values.
- [`dictionaryWithObjects:forKeys:count:`](dictionarywithobjects_forkeys_count_~f3760c.md) — Creates a dictionary containing a specified number of objects from a C array.
- [`init(objects:forKeys:)`](init(objects_forkeys_)~32f631.md) — Initializes a newly allocated dictionary with key-value pairs constructed from the provided arrays of keys and objects.
- [`init(objects:forKeys:count:)`](init(objects_forkeys_count_)~829050.md) — Initializes a newly allocated dictionary with the specified number of key-value pairs constructed from the provided C arrays of keys and objects.
- [`initWithObjectsAndKeys:`](initwithobjectsandkeys_~f504b5.md) — Initializes a newly allocated dictionary with entries constructed from the specified set of values and keys.
- [`init(object:forKey:)`](init(object_forkey_)~935c27.md) — Creates a dictionary containing a given key and value.
