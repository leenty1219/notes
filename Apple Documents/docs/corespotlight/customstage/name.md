---
title: "name"
path: /documentation/corespotlight/customstage/name
url: https://developer.apple.com/documentation/corespotlight/customstage/name
kind: property
module: CoreSpotlight
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+"
---

# name

*Type Property*

The name of the stage as you want it to appear in the pipeline.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+

```swift
static var name: String { get }
```

## Discussion

Keep stage names simple and descriptive, and don’t use the same stage name for multiple custom stage types.

## See Also

### Getting the stage metadata

- [`description`](description.md) — A human-readable description of what this stage does.
- [`inputTypes`](inputtypes.md) — The data types this stage accepts as input.
- [`outputType`](outputtype.md) — The data type this stage produces as output.
