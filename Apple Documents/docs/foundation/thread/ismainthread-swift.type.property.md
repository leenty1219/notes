---
title: "isMainThread"
path: /documentation/foundation/thread/ismainthread-swift.type.property
url: https://developer.apple.com/documentation/foundation/thread/ismainthread-swift.type.property
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isMainThread

*Type Property*

Returns a Boolean value that indicates whether the current thread is the main thread.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var isMainThread: Bool { get }
```

## Return Value

[`true`](../../swift/true.md) if the current thread is the main thread, otherwise [`false`](../../swift/false.md).

## See Also

### Working with the Main Thread

- [`isMainThread`](ismainthread-swift.property.md) — A Boolean value that indicates whether the receiver is the main thread.
- [`main`](main.md) — Returns the `NSThread` object representing the main thread.
