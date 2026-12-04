---
title: "kCFTypeSetCallBacks"
path: /documentation/corefoundation/kcftypesetcallbacks
url: https://developer.apple.com/documentation/corefoundation/kcftypesetcallbacks
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFTypeSetCallBacks

*Global Variable*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
let kCFTypeSetCallBacks: CFSetCallBacks
```

## Discussion

Predefined [`CFSetCallBacks`](cfsetcallbacks.md) structure containing a set of callbacks  appropriate for use when the values in a CFSet are all CFType-derived objects. The retain callback is [`CFRetain`](cfretain.md), the release callback is [`CFRelease`](cfrelease.md), the copy callback is [`CFCopyDescription(_:)`](cfcopydescription(__)~99a32c.md), the equal callback is [`CFEqual(_:_:)`](cfequal(____)~77aad6.md), and the hash callback is [`CFHash(_:)`](cfhash(__)~1e7c76.md). Therefore, if you use this constant when creating the collection, items are automatically retained when added to the collection, and released when removed from the collection.

## See Also

### Constants

- [`kCFCopyStringSetCallBacks`](kcfcopystringsetcallbacks.md) — Predefined [`CFSetCallBacks`](cfsetcallbacks.md) structure containing a set of callbacks  appropriate for use when the values in a set are all CFString objects. The retain callback makes an immutable copy of strings added to the set.
