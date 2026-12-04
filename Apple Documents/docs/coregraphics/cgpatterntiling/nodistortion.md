---
title: "CGPatternTiling.noDistortion"
path: /documentation/coregraphics/cgpatterntiling/nodistortion
url: https://developer.apple.com/documentation/coregraphics/cgpatterntiling/nodistortion
kind: case
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPatternTiling.noDistortion

*Case*

The pattern cell is not distorted when painted.The spacing between pattern cells may vary by as much as 1 devicepixel.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case noDistortion
```

## See Also

### Constants

- [`CGPatternTiling.constantSpacingMinimalDistortion`](constantspacingminimaldistortion.md) — Pattern cells are spaced consistently. Thepattern cell may be distorted by as much as 1 device pixel whenthe pattern is painted.
- [`CGPatternTiling.constantSpacing`](constantspacing.md) — Pattern cells are spaced consistently, as with [`CGPatternTiling.constantSpacingMinimalDistortion`](constantspacingminimaldistortion.md).The pattern cell may be distorted additionally to permit a moreefficient implementation.
