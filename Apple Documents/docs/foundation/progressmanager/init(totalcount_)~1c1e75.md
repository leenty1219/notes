---
title: "init(totalCount:)"
path: /documentation/foundation/progressmanager/init(totalcount:)
url: https://developer.apple.com/documentation/foundation/progressmanager/init(totalcount:)
kind: init
module: Foundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# init(totalCount:)

*Initializer*

Initializes `self` with `totalCount`.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
convenience init(totalCount: Int?)
```

## Parameters

- `totalCount`: Total units of work.

## Discussion

If `totalCount` is set to `nil`, `self` is indeterminate.
