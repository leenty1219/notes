---
title: "main"
path: /documentation/foundation/thread/main
url: https://developer.apple.com/documentation/foundation/thread/main
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# main

*Type Property*

Returns the `NSThread` object representing the main thread.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var main: Thread { get }
```

## Return Value

The `NSThread` object representing the main thread.

## See Also

### Working with the Main Thread

- [`isMainThread`](ismainthread-swift.type.property.md) — Returns a Boolean value that indicates whether the current thread is the main thread.
- [`isMainThread`](ismainthread-swift.property.md) — A Boolean value that indicates whether the receiver is the main thread.
