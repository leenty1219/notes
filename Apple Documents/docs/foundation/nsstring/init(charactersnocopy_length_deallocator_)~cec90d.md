---
title: "init(charactersNoCopy:length:deallocator:)"
path: /documentation/foundation/nsstring/init(charactersnocopy:length:deallocator:)
url: https://developer.apple.com/documentation/foundation/nsstring/init(charactersnocopy:length:deallocator:)
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(charactersNoCopy:length:deallocator:)

*Initializer*

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
convenience init(charactersNoCopy chars: UnsafeMutablePointer<unichar>, length len: Int, deallocator: ((UnsafeMutablePointer<unichar>, Int) -> Void)? = nil)
```
