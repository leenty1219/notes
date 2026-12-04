---
title: "initWithMorphology:"
path: /documentation/foundation/nsinflectionruleexplicit/initwithmorphology:
url: https://developer.apple.com/documentation/foundation/nsinflectionruleexplicit/initwithmorphology:
kind: method
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# initWithMorphology:

*Instance Method*

Creates an inflection rule with the given morphology.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```occ
- (instancetype) initWithMorphology:(NSMorphology *) morphology;
```

## Parameters

- `morphology`: The morphology this rule applies when inflecting.

## Return Value

An inflection rule that uses the given morphology.

## See Also

### Creating an Explicit Inflection Rule

- [`NSMorphology`](../nsmorphology.md) — A description of the grammatical properties of a string.
