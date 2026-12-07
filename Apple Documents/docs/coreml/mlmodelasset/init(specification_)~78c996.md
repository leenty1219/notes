---
title: "init(specification:)"
path: /documentation/coreml/mlmodelasset/init(specification:)
url: https://developer.apple.com/documentation/coreml/mlmodelasset/init(specification:)
kind: init
module: Core ML
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# init(specification:)

*Initializer*

Creates a model asset from an in-memory model specification.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
convenience init(specification specificationData: Data) throws
```

## Parameters

- `specificationData`: The contents of a `.mlmodel` as a data blob.

## See Also

### Creating a model asset

- [`init(specification:blobMapping:)`](init(specification_blobmapping_)~fd2680.md) — Construct a model asset from an ML Program specification by replacing blob file references with corresponding in-memory blobs.
- [`init(url:)`](init(url_)-43988~3f8a2a.md) — Constructs a ModelAsset from a compiled model URL.
