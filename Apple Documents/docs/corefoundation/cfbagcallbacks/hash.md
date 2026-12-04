---
title: "hash"
path: /documentation/corefoundation/cfbagcallbacks/hash
url: https://developer.apple.com/documentation/corefoundation/cfbagcallbacks/hash
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# hash

*Instance Property*

The callback used to compute a hash code for values in a collection. If `NULL`, the collection computes a hash code by converting the pointer value to an integer. See [`CFBagHashCallBack`](../cfbaghashcallback.md) for a description of this callback.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var hash: CFBagHashCallBack!
```
