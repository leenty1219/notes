---
title: "registerFilterName(_:)"
path: /documentation/coreimage/cifiltergenerator/registerfiltername(_:)
url: https://developer.apple.com/documentation/coreimage/cifiltergenerator/registerfiltername(_:)
kind: method
module: Core Image
platforms: "macOS 10.5+"
---

# registerFilterName(_:)

*Instance Method*

Registers the name associated with a filter chain.

**Availability:** macOS 10.5+

```swift
func registerFilterName(_ name: String)
```

## Parameters

- `name`: A unique name for the filter chain you want to register.

## Discussion

This method allows you to register the filter chain as a named filter in the Core Image filter repository. You can then create a `CIFilter` object from it using the [`init(name:)`](../cifilter-swift.class/init(name_)~532708.md) method of the [`CIFilter`](../cifilter-swift.class.md) class.
