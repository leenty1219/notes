---
title: "kCFCopyStringBagCallBacks"
path: /documentation/corefoundation/kcfcopystringbagcallbacks
url: https://developer.apple.com/documentation/corefoundation/kcfcopystringbagcallbacks
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFCopyStringBagCallBacks

*Global Variable*

Predefined [`CFBagCallBacks`](cfbagcallbacks.md) structure containing a set of callbacks appropriate for use when the values in a CFBag are all CFString objects. The bag makes immutable copies of the strings placed into it.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
let kCFCopyStringBagCallBacks: CFBagCallBacks
```

## See Also

### Constants

- [`kCFTypeBagCallBacks`](kcftypebagcallbacks.md)
