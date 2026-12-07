---
title: "describe"
path: /documentation/foundation/nsmaptablekeycallbacks/describe
url: https://developer.apple.com/documentation/foundation/nsmaptablekeycallbacks/describe
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# describe

*Instance Property*

Points to the function which produces an autoreleased NSString * describing the given element. If `NULL`, then the map table produces a generic string description.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var describe: ((NSMapTable<AnyObject, AnyObject>, UnsafeRawPointer) -> String?)?
```
