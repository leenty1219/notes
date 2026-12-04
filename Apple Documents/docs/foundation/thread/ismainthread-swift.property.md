---
title: "isMainThread"
path: /documentation/foundation/thread/ismainthread-swift.property
url: https://developer.apple.com/documentation/foundation/thread/ismainthread-swift.property
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isMainThread

*Instance Property*

A Boolean value that indicates whether the receiver is the main thread.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isMainThread: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if the receiver is the main thread, otherwise [`false`](../../swift/false.md).

## See Also

### Working with the Main Thread

- [`isMainThread`](ismainthread-swift.type.property.md) — Returns a Boolean value that indicates whether the current thread is the main thread.
- [`main`](main.md) — Returns the `NSThread` object representing the main thread.
