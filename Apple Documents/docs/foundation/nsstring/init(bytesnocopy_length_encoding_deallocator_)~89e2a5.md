---
title: "init(bytesNoCopy:length:encoding:deallocator:)"
path: /documentation/foundation/nsstring/init(bytesnocopy:length:encoding:deallocator:)
url: https://developer.apple.com/documentation/foundation/nsstring/init(bytesnocopy:length:encoding:deallocator:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(bytesNoCopy:length:encoding:deallocator:)

*Initializer*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init?(bytesNoCopy bytes: UnsafeMutableRawPointer, length len: Int, encoding: UInt, deallocator: ((UnsafeMutableRawPointer, Int) -> Void)? = nil)
```
