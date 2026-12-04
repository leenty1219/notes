---
title: "outputType"
path: /documentation/corespotlight/customstage/outputtype
url: https://developer.apple.com/documentation/corespotlight/customstage/outputtype
kind: property
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# outputType

*Type Property*

The data type this stage produces as output.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
static var outputType: SearchPipelineDataType { get }
```

## Discussion

Specify the type of data your custom stage supports. In the implementation of your type’s `execute` methods, generate a [`SearchPipelineData`](../searchpipelinedata.md) structure with the type of data you specified in this property.

The model considers your stage’s input types, output type, and other factors when determining whether to include the stage in a pipeline. When constructing the pipeline, the system maps the output from one stage to the input of the next.

## See Also

### Getting the stage metadata

- [`name`](name.md) — The name of the stage as you want it to appear in the pipeline.
- [`description`](description.md) — A human-readable description of what this stage does.
- [`inputTypes`](inputtypes.md) — The data types this stage accepts as input.
