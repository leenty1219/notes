---
title: "init(rawValue:)"
path: /documentation/coreml/mlupdateprogressevent/init(rawvalue:)
url: https://developer.apple.com/documentation/coreml/mlupdateprogressevent/init(rawvalue:)
kind: init
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# init(rawValue:)

*Initializer*

Creates a progress event for the given integer.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
init(rawValue: Int)
```

## Discussion

You do not use this initializer directly. Get update event types from the type properties, such as [`trainingBegin`](trainingbegin.md), [`miniBatchEnd`](minibatchend.md), or [`epochEnd`](epochend.md).
