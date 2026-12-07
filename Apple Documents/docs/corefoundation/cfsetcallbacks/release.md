---
title: "release"
path: /documentation/corefoundation/cfsetcallbacks/release
url: https://developer.apple.com/documentation/corefoundation/cfsetcallbacks/release
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# release

*Instance Property*

The callback used to release values as they are removed from the collection. If `NULL`, values are not released. See [`CFSetReleaseCallBack`](../cfsetreleasecallback.md) for a description of this callback.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var release: CFSetReleaseCallBack!
```
