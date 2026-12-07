---
title: "CFDictionaryReleaseCallBack"
path: /documentation/corefoundation/cfdictionaryreleasecallback
url: https://developer.apple.com/documentation/corefoundation/cfdictionaryreleasecallback
kind: typealias
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDictionaryReleaseCallBack

*Type Alias*

Prototype of a callback function used to release a key-value pair before it’s removed from a dictionary.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
typealias CFDictionaryReleaseCallBack = (CFAllocator?, UnsafeRawPointer?) -> Void
```

## Parameters

- `allocator`: The dictionary’s allocator.
- `value`: The value being removed from the dictionary.

## See Also

### Callbacks

- [`CFDictionaryApplierFunction`](cfdictionaryapplierfunction.md) — Prototype of a callback function that may be applied to every key-value pair in a dictionary.
- [`CFDictionaryCopyDescriptionCallBack`](cfdictionarycopydescriptioncallback.md) — Prototype of a callback function used to get a description of a value or key in a dictionary.
- [`CFDictionaryEqualCallBack`](cfdictionaryequalcallback.md) — Prototype of a callback function used to determine if two values or keys in a dictionary are equal.
- [`CFDictionaryHashCallBack`](cfdictionaryhashcallback.md) — Prototype of a callback function invoked to compute a hash code for a key. Hash codes are used when key-value pairs are accessed, added, or removed from a collection.
- [`CFDictionaryRetainCallBack`](cfdictionaryretaincallback.md) — Prototype of a callback function used to retain a value or key being added to a dictionary.
