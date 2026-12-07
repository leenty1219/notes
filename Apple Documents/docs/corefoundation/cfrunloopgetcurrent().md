---
title: "CFRunLoopGetCurrent()"
path: /documentation/corefoundation/cfrunloopgetcurrent()
url: https://developer.apple.com/documentation/corefoundation/cfrunloopgetcurrent()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFRunLoopGetCurrent()

*Function*

Returns the CFRunLoop object for the current thread.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFRunLoopGetCurrent() -> CFRunLoop!
```

## Return Value

Current thread’s run loop. Ownership follows the [The Get Rule](https://developer.apple.com/library/archive/documentation/CoreFoundation/Conceptual/CFMemoryMgmt/Concepts/Ownership.html#//apple_ref/doc/uid/20001148-SW1).

## Discussion

Each thread has exactly one run loop associated with it.

## See Also

### Related Documentation

- [Threading Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Multithreading/Introduction/Introduction.html#//apple_ref/doc/uid/10000057i)
- [Concurrency Programming Guide](https://developer.apple.com/library/archive/documentation/General/Conceptual/ConcurrencyProgrammingGuide/Introduction/Introduction.html#//apple_ref/doc/uid/TP40008091)

### Getting a Run Loop

- [`CFRunLoopGetMain()`](cfrunloopgetmain().md) — Returns the main CFRunLoop object.
