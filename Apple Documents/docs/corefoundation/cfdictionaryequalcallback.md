---
title: "CFDictionaryEqualCallBack"
path: /documentation/corefoundation/cfdictionaryequalcallback
url: https://developer.apple.com/documentation/corefoundation/cfdictionaryequalcallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDictionaryEqualCallBack

*Type Alias*

Prototype of a callback function used to determine if two values or keys in a dictionary are equal.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFDictionaryEqualCallBack = (UnsafeRawPointer?, UnsafeRawPointer?) -> DarwinBoolean
```

## Parameters

- `value1`: A value in the dictionary.
- `value2`: Another value in the dictionary.

## Discussion

This callback is passed to [`CFDictionaryCreate(_:_:_:_:_:_:)`](cfdictionarycreate(____________)~1dbf78.md) in a [`CFDictionaryKeyCallBacks`](cfdictionarykeycallbacks.md) and [`CFDictionaryValueCallBacks`](cfdictionaryvaluecallbacks.md) structure.

## See Also

### Callbacks

- [`CFDictionaryApplierFunction`](cfdictionaryapplierfunction.md) — Prototype of a callback function that may be applied to every key-value pair in a dictionary.
- [`CFDictionaryCopyDescriptionCallBack`](cfdictionarycopydescriptioncallback.md) — Prototype of a callback function used to get a description of a value or key in a dictionary.
- [`CFDictionaryHashCallBack`](cfdictionaryhashcallback.md) — Prototype of a callback function invoked to compute a hash code for a key. Hash codes are used when key-value pairs are accessed, added, or removed from a collection.
- [`CFDictionaryReleaseCallBack`](cfdictionaryreleasecallback.md) — Prototype of a callback function used to release a key-value pair before it’s removed from a dictionary.
- [`CFDictionaryRetainCallBack`](cfdictionaryretaincallback.md) — Prototype of a callback function used to retain a value or key being added to a dictionary.
