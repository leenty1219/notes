---
title: "retain"
path: /documentation/corefoundation/cfarraycallbacks/retain
url: https://developer.apple.com/documentation/corefoundation/cfarraycallbacks/retain
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# retain

*Instance Property*

The callback used to retain each value as they are added to the collection. If `NULL`, values are not retained. See [`CFArrayRetainCallBack`](../cfarrayretaincallback.md) for a description of this callback.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var retain: CFArrayRetainCallBack!
```
