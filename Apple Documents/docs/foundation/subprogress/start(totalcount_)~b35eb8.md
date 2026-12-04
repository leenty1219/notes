---
title: "start(totalCount:)"
path: /documentation/foundation/subprogress/start(totalcount:)
url: https://developer.apple.com/documentation/foundation/subprogress/start(totalcount:)
kind: method
module: Foundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# start(totalCount:)

*Instance Method*

Instantiates a ProgressManager which is a child to the parent from which `self` is returned.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
consuming func start(totalCount: Int?) -> ProgressManager
```

## Parameters

- `totalCount`: Total count of returned child `ProgressManager` instance.

## Return Value

A `ProgressManager` instance.
