---
title: "classLabels"
path: /documentation/coreml/mlmodeldescription/classlabels
url: https://developer.apple.com/documentation/coreml/mlmodeldescription/classlabels
kind: property
module: Core ML
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+"
---

# classLabels

*Instance Property*

An array of labels, which can be either strings or a numbers, for classifier models.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+, watchOS 7.0+

```swift
var classLabels: [Any]? { get }
```

## See Also

### Accessing metadata

- [`metadata`](metadata.md) — A dictionary of the model’s creation information, such as its description, author, version, and license.
- [`MLModelMetadataKey`](../mlmodelmetadatakey.md) — The set of keys the model uses to store values in its metadata dictionary.
