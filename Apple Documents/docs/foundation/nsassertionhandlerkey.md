---
title: "NSAssertionHandlerKey"
path: /documentation/foundation/nsassertionhandlerkey
url: https://developer.apple.com/documentation/foundation/nsassertionhandlerkey
kind: var
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSAssertionHandlerKey

*Global Variable*

A key with a corresponding value in the thread dictionary.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
let NSAssertionHandlerKey: String
```

## Discussion

If you need to customize the behavior of `NSAssertionHandler`, create a subclass, overriding [`handleFailureInMethod:object:file:lineNumber:description:`](nsassertionhandler/handlefailureinmethod_object_file_linenumber_description_~35b21c.md) and [`handleFailureInFunction:file:lineNumber:description:`](nsassertionhandler/handlefailureinfunction_file_linenumber_description_~2a8dde.md), and install your instance into the current thread’s attributes dictionary with this key.

## See Also

### Working with Thread Properties

- [`threadDictionary`](thread/threaddictionary.md) — The thread object’s dictionary.
- [`name`](thread/name.md) — The name of the receiver.
- [`stackSize`](thread/stacksize.md) — The stack size of the receiver, in bytes.
