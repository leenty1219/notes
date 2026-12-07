---
title: "kCFCopyStringSetCallBacks"
path: /documentation/corefoundation/kcfcopystringsetcallbacks
url: https://developer.apple.com/documentation/corefoundation/kcfcopystringsetcallbacks
kind: var
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# kCFCopyStringSetCallBacks

*Global Variable*

Predefined [`CFSetCallBacks`](cfsetcallbacks.md) structure containing a set of callbacks  appropriate for use when the values in a set are all CFString objects. The retain callback makes an immutable copy of strings added to the set.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
let kCFCopyStringSetCallBacks: CFSetCallBacks
```

## See Also

### Constants

- [`kCFTypeSetCallBacks`](kcftypesetcallbacks.md)
