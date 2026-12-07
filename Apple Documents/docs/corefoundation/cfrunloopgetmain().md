---
title: "CFRunLoopGetMain()"
path: /documentation/corefoundation/cfrunloopgetmain()
url: https://developer.apple.com/documentation/corefoundation/cfrunloopgetmain()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopGetMain()

*Function*

Returns the main CFRunLoop object.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopGetMain() -> CFRunLoop!
```

## Return Value

The main run loop. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## See Also

### Getting a Run Loop

- [`CFRunLoopGetCurrent()`](cfrunloopgetcurrent().md) — Returns the CFRunLoop object for the current thread.
