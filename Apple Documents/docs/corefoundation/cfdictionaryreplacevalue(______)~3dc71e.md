---
title: "CFDictionaryReplaceValue(_:_:_:)"
path: /documentation/corefoundation/cfdictionaryreplacevalue(_:_:_:)
url: https://developer.apple.com/documentation/corefoundation/cfdictionaryreplacevalue(_:_:_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDictionaryReplaceValue(_:_:_:)

*Function*

Replaces a value corresponding to a given key.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDictionaryReplaceValue(_ theDict: CFMutableDictionary!, _ key: UnsafeRawPointer!, _ value: UnsafeRawPointer!)
```

## Parameters

- `theDict`: The dictionary to modify.
- `key`: The key of the value to replace in `theDict`. If a key which matches `key` is present in the dictionary, the value is changed to the `value`, otherwise this function does nothing (“replace if present”).
- `value`: The new value for `key`. The `value` object is retained by `theDict` using the retain callback provided when `theDict` was created, and the old value is released. `value` must be of the type expected by the retain and release callbacks.

## See Also

### Modifying a Dictionary

- [`CFDictionaryAddValue(_:_:_:)`](cfdictionaryaddvalue(______)~c8ae93.md) — Adds a key-value pair to a dictionary if the specified key is not already present.
- [`CFDictionaryRemoveAllValues(_:)`](cfdictionaryremoveallvalues(__)~392434.md) — Removes all the key-value pairs from a dictionary, making it empty.
- [`CFDictionaryRemoveValue(_:_:)`](cfdictionaryremovevalue(____)~426751.md) — Removes a key-value pair.
- [`CFDictionarySetValue(_:_:_:)`](cfdictionarysetvalue(______)~751842.md) — Sets the value corresponding to a given key.
