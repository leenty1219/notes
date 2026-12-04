---
title: "CFDictionaryRemoveAllValues(_:)"
path: /documentation/corefoundation/cfdictionaryremoveallvalues(_:)
url: https://developer.apple.com/documentation/corefoundation/cfdictionaryremoveallvalues(_:)
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDictionaryRemoveAllValues(_:)

*Function*

Removes all the key-value pairs from a dictionary, making it empty.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDictionaryRemoveAllValues(_ theDict: CFMutableDictionary!)
```

## Parameters

- `theDict`: The dictionary to modify.

## See Also

### Modifying a Dictionary

- [`CFDictionaryAddValue(_:_:_:)`](cfdictionaryaddvalue(______)~c8ae93.md) — Adds a key-value pair to a dictionary if the specified key is not already present.
- [`CFDictionaryRemoveValue(_:_:)`](cfdictionaryremovevalue(____)~426751.md) — Removes a key-value pair.
- [`CFDictionaryReplaceValue(_:_:_:)`](cfdictionaryreplacevalue(______)~3dc71e.md) — Replaces a value corresponding to a given key.
- [`CFDictionarySetValue(_:_:_:)`](cfdictionarysetvalue(______)~751842.md) — Sets the value corresponding to a given key.
