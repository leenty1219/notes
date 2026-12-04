---
title: "loadContentsOfURL:configuration:completionHandler:"
path: /documentation/coreml/mlcomputeplan-85vdw/loadcontentsofurl:configuration:completionhandler:
url: https://developer.apple.com/documentation/coreml/mlcomputeplan-85vdw/loadcontentsofurl:configuration:completionhandler:
kind: method
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# loadContentsOfURL:configuration:completionHandler:

*Type Method*

Construct the compute plan of a model asynchronously given the location of its on-disk representation.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```occ
+ (void) loadContentsOfURL:(NSURL *) url configuration:(MLModelConfiguration *) configuration completionHandler:(void (^)(MLComputePlan *computePlan, NSError *error)) handler;
```

## Parameters

- `url`: The location of its on-disk representation (.mlmodelc directory).
- `configuration`: The model configuration.
- `handler`: When the compute plan is constructed successfully or unsuccessfully, the completion handler is invoked with a valid MLComputePlan instance or NSError object.

## See Also

### Loading a compute plan

- [`loadModelAsset:configuration:completionHandler:`](loadmodelasset_configuration_completionhandler_~52c09f.md) — Construct the compute plan of a model asynchronously given the model asset.
