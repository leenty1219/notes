---
title: "callStackReturnAddresses"
path: /documentation/foundation/thread/callstackreturnaddresses
url: https://developer.apple.com/documentation/foundation/thread/callstackreturnaddresses
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# callStackReturnAddresses

*Type Property*

Returns an array containing the call stack return addresses.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var callStackReturnAddresses: [NSNumber] { get }
```

## Return Value

An array containing the call stack return addresses. Each element is an `NSNumber` object containing an `NSUInteger` value.

## See Also

### Querying the Environment

- [`isMultiThreaded()`](ismultithreaded().md) — Returns whether the application is multithreaded.
- [`current`](current.md) — Returns the thread object representing the current thread of execution.
- [`callStackSymbols`](callstacksymbols.md) — Returns an array containing the call stack symbols.
