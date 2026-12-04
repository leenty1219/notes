---
title: "CFDictionaryRemoveValue(_:_:)"
path: /documentation/corefoundation/cfdictionaryremovevalue(_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdictionaryremovevalue(_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDictionaryRemoveValue(_:_:)

*Function*

Removes a key-value pair.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDictionaryRemoveValue(_ theDict: CFMutableDictionary!, _ key: UnsafeRawPointer!)
```

## Parameters

- `theDict`: The dictionary to modify.
- `key`: The key of the value to remove from `theDict`. If a key which matches `key` is present in `theDict`, the key-value pair is removed from the dictionary, otherwise this function does nothing (“remove if present”).

## See Also

### Modifying a Dictionary

- [`CFDictionaryAddValue(_:_:_:)`](cfdictionaryaddvalue(______)~c8ae93.md) — Adds a key-value pair to a dictionary if the specified key is not already present.
- [`CFDictionaryRemoveAllValues(_:)`](cfdictionaryremoveallvalues(__)~392434.md) — Removes all the key-value pairs from a dictionary, making it empty.
- [`CFDictionaryReplaceValue(_:_:_:)`](cfdictionaryreplacevalue(______)~3dc71e.md) — Replaces a value corresponding to a given key.
- [`CFDictionarySetValue(_:_:_:)`](cfdictionarysetvalue(______)~751842.md) — Sets the value corresponding to a given key.
