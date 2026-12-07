---
title: "retain"
path: /documentation/foundation/nsmaptablevaluecallbacks/retain
url: https://developer.apple.com/documentation/foundation/nsmaptablevaluecallbacks/retain
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# retain

*Instance Property*

Points to the function that increments a reference count for the given element. If `NULL`, then nothing is done for reference counting.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var retain: ((NSMapTable<AnyObject, AnyObject>, UnsafeRawPointer) -> Void)?
```
