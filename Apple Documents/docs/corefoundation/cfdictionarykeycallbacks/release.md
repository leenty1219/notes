---
title: "release"
path: /documentation/corefoundation/cfdictionarykeycallbacks/release
url: https://developer.apple.com/documentation/corefoundation/cfdictionarykeycallbacks/release
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# release

*Instance Property*

The callback used to release keys as they are removed from the dictionary. If `NULL`, keys are not released. See [`CFDictionaryReleaseCallBack`](../cfdictionaryreleasecallback.md) for a description of this callback.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var release: CFDictionaryReleaseCallBack!
```
