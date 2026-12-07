---
title: "CFDictionaryContainsKey(_:_:)"
path: /documentation/corefoundation/cfdictionarycontainskey(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdictionarycontainskey(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDictionaryContainsKey(_:_:)

*Function*

Returns a Boolean value that indicates whether a given key is in a dictionary.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDictionaryContainsKey(_ theDict: CFDictionary!, _ key: UnsafeRawPointer!) -> Bool
```

## Parameters

- `theDict`: The dictionary to examine.
- `key`: The key for which to find matches in `theDict`. The key hash and equal callbacks provided when the dictionary was created, are used to compare. If the hash callback is `NULL`, `key` is treated as a pointer and converted to an integer. If the equal callback is `NULL`, pointer equality (in C, ==) is used. If `key`, or any of the keys in the dictionary, is not understood by the equal callback, the behavior is undefined.

## Return Value

`true` if `key` is in the dictionary, otherwise `false`.

## See Also

### Examining a dictionary

- [`CFDictionaryContainsValue(_:_:)`](cfdictionarycontainsvalue(____)~459d2c.md) — Returns a Boolean value that indicates whether a given value is in a dictionary.
- [`CFDictionaryGetCount(_:)`](cfdictionarygetcount(__)~c94546.md) — Returns the number of key-value pairs in a dictionary.
- [`CFDictionaryGetCountOfKey(_:_:)`](cfdictionarygetcountofkey(____)~7a21f0.md) — Returns the number of times a key occurs in a dictionary.
- [`CFDictionaryGetCountOfValue(_:_:)`](cfdictionarygetcountofvalue(____)~079f40.md) — Counts the number of times a given value occurs in the dictionary.
- [`CFDictionaryGetKeysAndValues(_:_:_:)`](cfdictionarygetkeysandvalues(______)~e427d3.md) — Fills two buffers with the keys and values from a dictionary.
- [`CFDictionaryGetValue(_:_:)`](cfdictionarygetvalue(____)~474475.md) — Returns the value associated with a given key.
- [`CFDictionaryGetValueIfPresent(_:_:_:)`](cfdictionarygetvalueifpresent(______)~aaa40d.md) — Returns a Boolean value that indicates whether a given value for a given key is in a dictionary, and returns that value indirectly if it exists.
