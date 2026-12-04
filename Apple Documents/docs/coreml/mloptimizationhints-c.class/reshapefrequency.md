---
title: "reshapeFrequency"
path: /documentation/coreml/mloptimizationhints-c.class/reshapefrequency
url: https://developer.apple.com/documentation/coreml/mloptimizationhints-c.class/reshapefrequency
kind: property
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# reshapeFrequency

*Instance Property*

The anticipated reshape frequency

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```occ
@property (nonatomic, assign, readwrite) MLReshapeFrequencyHint reshapeFrequency;
```

## Discussion

CoreML framework needs to reshape the model with new shapes for models with flexible input. Specify the anticipated reshape frequency (frequent or infrequent), so that the framework can optimize for fast shape switching or fast prediction on seen shapes.

The default value is frequent, which means CoreML tries to switch to new shapes as fast as possible
