---
title: "CFDictionaryGetCountOfValue(_:_:)"
path: /documentation/corefoundation/cfdictionarygetcountofvalue(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdictionarygetcountofvalue(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDictionaryGetCountOfValue(_:_:)

*Function*

Counts the number of times a given value occurs in the dictionary.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDictionaryGetCountOfValue(_ theDict: CFDictionary!, _ value: UnsafeRawPointer!) -> CFIndex
```

## Parameters

- `theDict`: The dictionary to examine.
- `value`: The value for which to find matches in `theDict`. The value equal callback provided when the dictionary was created is used to compare. If the equal callback was `NULL`, pointer equality (in C, ==) is used. If `value`, or any other value in the dictionary, is not understood by the equal callback, the behavior is undefined.

## Return Value

The number of times the `value` occurs in `theDict`.

## See Also

### Examining a dictionary

- [`CFDictionaryContainsKey(_:_:)`](cfdictionarycontainskey(____)~2ec035.md) — Returns a Boolean value that indicates whether a given key is in a dictionary.
- [`CFDictionaryContainsValue(_:_:)`](cfdictionarycontainsvalue(____)~459d2c.md) — Returns a Boolean value that indicates whether a given value is in a dictionary.
- [`CFDictionaryGetCount(_:)`](cfdictionarygetcount(__)~c94546.md) — Returns the number of key-value pairs in a dictionary.
- [`CFDictionaryGetCountOfKey(_:_:)`](cfdictionarygetcountofkey(____)~7a21f0.md) — Returns the number of times a key occurs in a dictionary.
- [`CFDictionaryGetKeysAndValues(_:_:_:)`](cfdictionarygetkeysandvalues(______)~e427d3.md) — Fills two buffers with the keys and values from a dictionary.
- [`CFDictionaryGetValue(_:_:)`](cfdictionarygetvalue(____)~474475.md) — Returns the value associated with a given key.
- [`CFDictionaryGetValueIfPresent(_:_:_:)`](cfdictionarygetvalueifpresent(______)~aaa40d.md) — Returns a Boolean value that indicates whether a given value for a given key is in a dictionary, and returns that value indirectly if it exists.
