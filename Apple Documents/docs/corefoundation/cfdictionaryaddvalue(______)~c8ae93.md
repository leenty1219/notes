---
title: "CFDictionaryAddValue(_:_:_:)"
path: /documentation/corefoundation/cfdictionaryaddvalue(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdictionaryaddvalue(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDictionaryAddValue(_:_:_:)

*Function*

Adds a key-value pair to a dictionary if the specified key is not already present.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDictionaryAddValue(_ theDict: CFMutableDictionary!, _ key: UnsafeRawPointer!, _ value: UnsafeRawPointer!)
```

## Parameters

- `theDict`: The dictionary to modify. If the dictionary is a fixed-capacity dictionary and it is full before this operation, the behavior is undefined.
- `key`: The key for the value to add to the dictionary—a CFType object or a pointer value. The `key` is retained by the dictionary using the retain callback provided when the dictionary was created, so must be of the type expected by the callback. If a key which matches `key` is already present in the dictionary, this function does nothing (“add if absent”).
- `value`: A CFType object or a pointer value to add to the dictionary. The `value` is retained by the dictionary using the retain callback provided when the dictionary was created, so must be of the type expected by the callback.

## See Also

### Modifying a Dictionary

- [`CFDictionaryRemoveAllValues(_:)`](cfdictionaryremoveallvalues(__)~392434.md) — Removes all the key-value pairs from a dictionary, making it empty.
- [`CFDictionaryRemoveValue(_:_:)`](cfdictionaryremovevalue(____)~426751.md) — Removes a key-value pair.
- [`CFDictionaryReplaceValue(_:_:_:)`](cfdictionaryreplacevalue(______)~3dc71e.md) — Replaces a value corresponding to a given key.
- [`CFDictionarySetValue(_:_:_:)`](cfdictionarysetvalue(______)~751842.md) — Sets the value corresponding to a given key.
