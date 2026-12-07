---
title: "InflectionRule.explicit(_:)"
path: /documentation/foundation/inflectionrule/explicit(_:)
url: https://developer.apple.com/documentation/foundation/inflectionrule/explicit(_:)
kind: case
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# InflectionRule.explicit(_:)

*Case*

An inflection rule that uses a morphology instance to determine how to inflect attribued strings.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
case explicit(Morphology)
```

## Parameters

- `Morphology`: The [`Morphology`](../morphology.md) instance to use when applying this rule.

## See Also

### Inflection Rule Behaviors

- [`InflectionRule.automatic`](automatic.md) — An inflection rule that performs automatic grammar agreement with default transformations.
