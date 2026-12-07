---
title: "kCFTypeBagCallBacks"
path: /documentation/corefoundation/kcftypebagcallbacks
url: https://developer.apple.com/documentation/corefoundation/kcftypebagcallbacks
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFTypeBagCallBacks

*Global Variable*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
let kCFTypeBagCallBacks: CFBagCallBacks
```

## Discussion

Predefined [`CFBagCallBacks`](cfbagcallbacks.md) structure containing a set of callbacks appropriate for use when the values in a CFBag are all CFType-derived objects. The retain callback is `CFRetain`, the release callback is `CFRelease`, the copy callback is `CFCopyDescription`, the equal callback is `CFEqual`, and the hash callback is `CFHash`. Therefore, if you use this constant when creating the collection, items are automatically retained when added to the collection, and released when removed from the collection.

## See Also

### Constants

- [`kCFCopyStringBagCallBacks`](kcfcopystringbagcallbacks.md) — Predefined [`CFBagCallBacks`](cfbagcallbacks.md) structure containing a set of callbacks appropriate for use when the values in a CFBag are all CFString objects. The bag makes immutable copies of the strings placed into it.
