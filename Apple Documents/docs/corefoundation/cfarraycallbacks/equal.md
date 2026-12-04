---
title: "equal"
path: /documentation/corefoundation/cfarraycallbacks/equal
url: https://developer.apple.com/documentation/corefoundation/cfarraycallbacks/equal
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# equal

*Instance Property*

The callback used to compare values in the array for equality for some operations. If `NULL`, the collection will use pointer equality to compare values in the collection. See [`CFArrayEqualCallBack`](../cfarrayequalcallback.md) for a description of this callback.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var equal: CFArrayEqualCallBack!
```
