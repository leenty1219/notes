---
title: "count"
path: /documentation/coreaudiotypes/audiochannellayout/unsafemutablepointer/count
url: https://developer.apple.com/documentation/coreaudiotypes/audiochannellayout/unsafemutablepointer/count
kind: property
module: Core Audio Types
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# count

*Instance Property*

The number of `AudioChannelDescription`s

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var count: Int { get nonmutating set }
```

## Discussion

Warning: Setting a new value will not change the allocated size and may result in invalid access past the allocation.
