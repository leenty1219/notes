---
title: "loadModelAsset:configuration:completionHandler:"
path: /documentation/coreml/mlcomputeplan-85vdw/loadmodelasset:configuration:completionhandler:
url: https://developer.apple.com/documentation/coreml/mlcomputeplan-85vdw/loadmodelasset:configuration:completionhandler:
kind: method
module: Core ML
platforms: "iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+"
---

# loadModelAsset:configuration:completionHandler:

*Type Method*

Construct the compute plan of a model asynchronously given the model asset.

**Availability:** iOS 17.4+, iPadOS 17.4+, Mac Catalyst 17.4+, macOS 14.4+, tvOS 17.4+, visionOS 1.1+, watchOS 10.4+

```occ
+ (void) loadModelAsset:(MLModelAsset *) asset configuration:(MLModelConfiguration *) configuration completionHandler:(void (^)(MLComputePlan *computePlan, NSError *error)) handler;
```

## Parameters

- `asset`: The model asset.
- `configuration`: The model configuration.
- `handler`: When the compute plan is constructed successfully or unsuccessfully, the completion handler is invoked with a valid MLComputePlan instance or NSError object.

## See Also

### Loading a compute plan

- [`loadContentsOfURL:configuration:completionHandler:`](loadcontentsofurl_configuration_completionhandler_~307c07.md) — Construct the compute plan of a model asynchronously given the location of its on-disk representation.
