---
title: "release"
path: /documentation/corefoundation/cfdictionaryvaluecallbacks/release
url: https://developer.apple.com/documentation/corefoundation/cfdictionaryvaluecallbacks/release
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# release

*Instance Property*

The callback used to release values as they are removed from the dictionary. If `NULL`, values are not released. See [`CFDictionaryReleaseCallBack`](../cfdictionaryreleasecallback.md) for a description of this callback.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var release: CFDictionaryReleaseCallBack!
```
