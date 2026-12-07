---
title: "dictionaryWithDictionary:"
path: /documentation/foundation/nsdictionary/dictionarywithdictionary:
url: https://developer.apple.com/documentation/foundation/nsdictionary/dictionarywithdictionary:
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# dictionaryWithDictionary:

*Type Method*

Creates a dictionary containing the keys and values from another given dictionary.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) dictionaryWithDictionary:(NSDictionary<id,id> *) dict;
```

## Parameters

- `dict`: A dictionary containing the keys and values with which to initialize the new dictionary.

## Return Value

A new dictionary containing the keys and values found in `dict`.

## See Also

### Creating a Dictionary from Another Dictionary

- [`init(dictionary:)`](init(dictionary_)-9fw1u~2b47d2.md) — Initializes a newly allocated dictionary by placing in it the keys and values contained in another given dictionary.
- [`init(dictionary:copyItems:)`](init(dictionary_copyitems_)~34c18c.md) — Initializes a newly allocated dictionary using the objects contained in another given dictionary.
