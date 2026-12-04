---
title: "init(image:options:)"
path: /documentation/coreimage/cisampler/init(image:options:)
url: https://developer.apple.com/documentation/coreimage/cisampler/init(image:options:)
kind: init
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# init(image:options:)

*Initializer*

Initializes the sampler with an image object using options specified in a dictionary.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```swift
init(image im: CIImage, options dict: [AnyHashable : Any]? = nil)
```

## Parameters

- `im`: The image to initialize the sampler with.
- `dict`: A dictionary that contains options specified as key-value pairs. See [Sampler Option Keys](../sampler-option-keys.md).

## See Also

### Initializing a Sampler

- [`init(image:)`](init(image_)~628fef.md) — Initializes a sampler with an image object.
