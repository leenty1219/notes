---
title: "current"
path: /documentation/foundation/thread/current
url: https://developer.apple.com/documentation/foundation/thread/current
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# current

*Type Property*

Returns the thread object representing the current thread of execution.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var current: Thread { get }
```

## Return Value

A thread object representing the current thread of execution.

## See Also

### Related Documentation

- [`detachNewThreadSelector(_:toTarget:with:)`](detachnewthreadselector(__totarget_with_)~d0d341.md) — Detaches a new thread and uses the specified selector as the thread entry point.

### Querying the Environment

- [`isMultiThreaded()`](ismultithreaded().md) — Returns whether the application is multithreaded.
- [`callStackReturnAddresses`](callstackreturnaddresses.md) — Returns an array containing the call stack return addresses.
- [`callStackSymbols`](callstacksymbols.md) — Returns an array containing the call stack symbols.
