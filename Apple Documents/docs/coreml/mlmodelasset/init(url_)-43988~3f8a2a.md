---
title: "init(url:)"
path: /documentation/coreml/mlmodelasset/init(url:)-43988
url: https://developer.apple.com/documentation/coreml/mlmodelasset/init(url:)-43988
kind: init
module: Core ML
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# init(url:)

*Initializer*

Constructs a ModelAsset from a compiled model URL.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
convenience init(url compiledModelURL: URL) throws
```

## Parameters

- `compiledModelURL`: Location on the disk where the model asset is present.

## Return Value

A model asset or nil if there is an error.

## See Also

### Creating a model asset

- [`init(specification:)`](init(specification_)~78c996.md) — Creates a model asset from an in-memory model specification.
- [`init(specification:blobMapping:)`](init(specification_blobmapping_)~fd2680.md) — Construct a model asset from an ML Program specification by replacing blob file references with corresponding in-memory blobs.
