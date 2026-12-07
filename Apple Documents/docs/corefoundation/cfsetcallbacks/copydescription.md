---
title: "copyDescription"
path: /documentation/corefoundation/cfsetcallbacks/copydescription
url: https://developer.apple.com/documentation/corefoundation/cfsetcallbacks/copydescription
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# copyDescription

*Instance Property*

The callback used to create a descriptive string representation of each value in the collection. If `NULL`, the collection will create a simple description of each value. See [`CFSetCopyDescriptionCallBack`](../cfsetcopydescriptioncallback.md) for a description of this callback.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var copyDescription: CFSetCopyDescriptionCallBack!
```
