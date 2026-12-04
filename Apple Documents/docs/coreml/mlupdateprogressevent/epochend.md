---
title: "epochEnd"
path: /documentation/coreml/mlupdateprogressevent/epochend
url: https://developer.apple.com/documentation/coreml/mlupdateprogressevent/epochend
kind: property
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# epochEnd

*Type Property*

An event that represents the end of training epoch.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
static var epochEnd: MLUpdateProgressEvent { get }
```

## See Also

### Getting progress event types

- [`trainingBegin`](trainingbegin.md) — An event that represents the start of training.
- [`miniBatchEnd`](minibatchend.md) — An event that represents the end of a mini-batch within a training epoch.
