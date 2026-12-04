---
title: "current"
path: /documentation/foundation/nsassertionhandler/current
url: https://developer.apple.com/documentation/foundation/nsassertionhandler/current
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# current

*Type Property*

Returns the `NSAssertionHandler` object associated with the current thread.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var current: NSAssertionHandler { get }
```

## Return Value

The `NSAssertionHandler` object associated with the current thread.

## Discussion

If no assertion handler is associated with the current thread, this method creates one and assigns it to the thread.
