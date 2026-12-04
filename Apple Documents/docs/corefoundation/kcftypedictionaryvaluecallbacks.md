---
title: "kCFTypeDictionaryValueCallBacks"
path: /documentation/corefoundation/kcftypedictionaryvaluecallbacks
url: https://developer.apple.com/documentation/corefoundation/kcftypedictionaryvaluecallbacks
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFTypeDictionaryValueCallBacks

*Global Variable*

Predefined [`CFDictionaryValueCallBacks`](cfdictionaryvaluecallbacks.md) structure containing a set of callbacks appropriate for use when the values in a CFDictionary are all CFType-derived objects.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
let kCFTypeDictionaryValueCallBacks: CFDictionaryValueCallBacks
```

## Discussion

The retain callback is `CFRetain`, the release callback is `CFRelease`, the copy callback is `CFCopyDescription`, and the equal callback is `CFEqual`. Therefore, if you use a pointer to this constant when creating the dictionary, values are automatically retained when added to the collection, and released when removed from the collection.

## See Also

### Constants

- [`kCFCopyStringDictionaryKeyCallBacks`](kcfcopystringdictionarykeycallbacks.md) — Predefined [`CFDictionaryKeyCallBacks`](cfdictionarykeycallbacks.md) structure containing a set of callbacks appropriate for use when the keys of a CFDictionary are all CFString objects, which may be mutable and need to be copied in orde...
- [`kCFTypeDictionaryKeyCallBacks`](kcftypedictionarykeycallbacks.md) — Predefined [`CFDictionaryKeyCallBacks`](cfdictionarykeycallbacks.md) structure containing a set of callbacks appropriate for use when the keys of a CFDictionary are all CFType-derived objects.
