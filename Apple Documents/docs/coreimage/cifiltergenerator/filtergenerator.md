---
title: "filterGenerator"
path: /documentation/coreimage/cifiltergenerator/filtergenerator
url: https://developer.apple.com/documentation/coreimage/cifiltergenerator/filtergenerator
kind: method
module: Core Image
platforms: "macOS 10.5+"
---

# filterGenerator

*Type Method*

Creates and returns an empty filter generator object.

**Availability:** macOS 10.5+

```occ
+ (CIFilterGenerator *) filterGenerator;
```

## Return Value

A [`CIFilterGenerator`](../cifiltergenerator.md) object.

## Discussion

You use the returned object to connect two or more [`CIFilter`](../cifilter-swift.class.md) objects and input images. It is also valid to have only one [`CIFilter`](../cifilter-swift.class.md) object in a filter generator.

## See Also

### Related Documentation

- [Core Image Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/CoreImaging/ci_intro/ci_intro.html#//apple_ref/doc/uid/TP30001185)
- [Core Image Filter Reference](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Reference/CoreImageFilterReference/index.html#//apple_ref/doc/uid/TP40004346)

### Creating Filter Generator Objects

- [`filterGeneratorWithContentsOfURL:`](filtergeneratorwithcontentsofurl_~c083c3.md) — Creates and returns a filter generator object and initializes it with the contents of a filter generator file.
