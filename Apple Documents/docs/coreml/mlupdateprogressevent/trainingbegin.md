---
title: "trainingBegin"
path: /documentation/coreml/mlupdateprogressevent/trainingbegin
url: https://developer.apple.com/documentation/coreml/mlupdateprogressevent/trainingbegin
kind: property
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# trainingBegin

*Type Property*

An event that represents the start of training.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
static var trainingBegin: MLUpdateProgressEvent { get }
```

## See Also

### Getting progress event types

- [`miniBatchEnd`](minibatchend.md) — An event that represents the end of a mini-batch within a training epoch.
- [`epochEnd`](epochend.md) — An event that represents the end of training epoch.
