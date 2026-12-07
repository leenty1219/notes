---
title: "filter()"
path: /documentation/coreimage/cifiltergenerator/filter()
url: https://developer.apple.com/documentation/coreimage/cifiltergenerator/filter()
kind: method
module: Core Image
platforms: "macOS 10.5+"
---

# filter()

*Instance Method*

Creates a filter object based on the filter chain.

**Availability:** macOS 10.5+

```swift
func filter() -> CIFilter
```

## Return Value

A `CIFilter` object.

## Discussion

The topology of the filter chain is immutable, meaning that any changes you make to the filter chain are not reflected in the filter. The returned filter holds the export input and output keys.
