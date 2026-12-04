---
title: "byMoving"
path: /documentation/foundation/nsfileversion/replacingoptions/bymoving
url: https://developer.apple.com/documentation/foundation/nsfileversion/replacingoptions/bymoving
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# byMoving

*Type Property*

An option to perform replacing by moving a file.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var byMoving: NSFileVersion.ReplacingOptions { get }
```

## Discussion

This option results in moving the old version of the file out of the version store instead of copying the new contents into the file’s version. Use this option in conjunction with a file coordinator to make sure the operation is coordinated with other clients of the file.
