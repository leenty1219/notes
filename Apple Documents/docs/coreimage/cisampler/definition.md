---
title: "definition"
path: /documentation/coreimage/cisampler/definition
url: https://developer.apple.com/documentation/coreimage/cisampler/definition
kind: property
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# definition

*Instance Property*

The domain of definition (DOD) of the sampler

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
var definition: CIFilterShape { get }
```

## Discussion

The DOD contains all nontransparent pixels produced by referencing the sampler.

## See Also

### Getting Information About the Sampler Object

- [`extent`](extent.md) — The rectangle that specifies the extent of the sampler
