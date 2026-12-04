---
title: "CFDictionaryGetCount(_:)"
path: /documentation/corefoundation/cfdictionarygetcount(_:)
url: https://developer.apple.com/documentation/corefoundation/cfdictionarygetcount(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDictionaryGetCount(_:)

*Function*

Returns the number of key-value pairs in a dictionary.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDictionaryGetCount(_ theDict: CFDictionary!) -> CFIndex
```

## Parameters

- `theDict`: The dictionary to examine.

## Return Value

The number of number of key-value pairs in `theDict`.

## See Also

### Examining a dictionary

- [`CFDictionaryContainsKey(_:_:)`](cfdictionarycontainskey(____)~2ec035.md) — Returns a Boolean value that indicates whether a given key is in a dictionary.
- [`CFDictionaryContainsValue(_:_:)`](cfdictionarycontainsvalue(____)~459d2c.md) — Returns a Boolean value that indicates whether a given value is in a dictionary.
- [`CFDictionaryGetCountOfKey(_:_:)`](cfdictionarygetcountofkey(____)~7a21f0.md) — Returns the number of times a key occurs in a dictionary.
- [`CFDictionaryGetCountOfValue(_:_:)`](cfdictionarygetcountofvalue(____)~079f40.md) — Counts the number of times a given value occurs in the dictionary.
- [`CFDictionaryGetKeysAndValues(_:_:_:)`](cfdictionarygetkeysandvalues(______)~e427d3.md) — Fills two buffers with the keys and values from a dictionary.
- [`CFDictionaryGetValue(_:_:)`](cfdictionarygetvalue(____)~474475.md) — Returns the value associated with a given key.
- [`CFDictionaryGetValueIfPresent(_:_:_:)`](cfdictionarygetvalueifpresent(______)~aaa40d.md) — Returns a Boolean value that indicates whether a given value for a given key is in a dictionary, and returns that value indirectly if it exists.
