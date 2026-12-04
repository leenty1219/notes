---
title: "filterGeneratorWithContentsOfURL:"
path: /documentation/coreimage/cifiltergenerator/filtergeneratorwithcontentsofurl:
url: https://developer.apple.com/documentation/coreimage/cifiltergenerator/filtergeneratorwithcontentsofurl:
kind: method
module: Core Image
platforms: "macOS 10.5+"
---

# filterGeneratorWithContentsOfURL:

*Type Method*

Creates and returns a filter generator object and initializes it with the contents of a filter generator file.

**Availability:** macOS 10.5+

```occ
+ (CIFilterGenerator *) filterGeneratorWithContentsOfURL:(NSURL *) aURL;
```

## Parameters

- `aURL`: The location of a filter generator file.

## Return Value

A [`CIFilterGenerator`](../cifiltergenerator.md) object;  returns `nil` if the file can’t be read.

## See Also

### Creating Filter Generator Objects

- [`filterGenerator`](filtergenerator.md) — Creates and returns an empty filter generator object.
