---
title: "model"
path: /documentation/coreml/mlupdatecontext/model
url: https://developer.apple.com/documentation/coreml/mlupdatecontext/model
kind: property
module: Core ML
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+"
---

# model

*Instance Property*

The underlying Core ML model stored in memory.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+, watchOS 6.0+

```swift
var model: any MLModel & MLWritable { get }
```

## See Also

### Saving an updated model

- [`MLWritable`](../mlwritable.md) — A set of methods that saves a machine learning type to the file system.
