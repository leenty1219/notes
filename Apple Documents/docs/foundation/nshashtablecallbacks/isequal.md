---
title: "isEqual"
path: /documentation/foundation/nshashtablecallbacks/isequal
url: https://developer.apple.com/documentation/foundation/nshashtablecallbacks/isequal
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# isEqual

*Instance Property*

Points to the function that compares second and third parameters. If `NULL`, then == is used for comparison.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var isEqual: ((NSHashTable<AnyObject>, UnsafeRawPointer, UnsafeRawPointer) -> ObjCBool)?
```
