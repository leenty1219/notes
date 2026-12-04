---
title: "equal"
path: /documentation/corefoundation/cfdictionaryvaluecallbacks/equal
url: https://developer.apple.com/documentation/corefoundation/cfdictionaryvaluecallbacks/equal
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# equal

*Instance Property*

The callback used to compare values in the dictionary for equality. If `NULL`, the collection will use pointer equality to compare values in the collection. See [`CFDictionaryEqualCallBack`](../cfdictionaryequalcallback.md) for a description of this callback.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var equal: CFDictionaryEqualCallBack!
```
