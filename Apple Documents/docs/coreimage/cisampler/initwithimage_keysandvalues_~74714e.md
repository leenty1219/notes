---
title: "initWithImage:keysAndValues:"
path: /documentation/coreimage/cisampler/initwithimage:keysandvalues:
url: https://developer.apple.com/documentation/coreimage/cisampler/initwithimage:keysandvalues:
kind: method
module: Core Image
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+"
---

# initWithImage:keysAndValues:

*Instance Method*

Initializes the sampler with an image object using options specified as key-value pairs.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.4+, tvOS 9.0+, visionOS 1.0+

```occ
- (instancetype) initWithImage:(CIImage *) im keysAndValues:(id) key0;
```

## Parameters

- `im`: The image object to initialize the sampler with.
- `key0`: A list of key-value pairs that represent options.  Each key needs to be followed by that appropriate value. You can supply one or more key-value pairs. Use `nil` to specify the end of the key-value options. See [Sampler Option Keys](../sampler-option-keys.md).

## See Also

### Initializing a Sampler

- [`init(image:)`](init(image_)~628fef.md) — Initializes a sampler with an image object.
- [`init(image:options:)`](init(image_options_)~55c506.md) — Initializes the sampler with an image object using options specified in a dictionary.
