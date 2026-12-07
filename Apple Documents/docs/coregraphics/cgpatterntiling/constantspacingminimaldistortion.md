---
title: "CGPatternTiling.constantSpacingMinimalDistortion"
path: /documentation/coregraphics/cgpatterntiling/constantspacingminimaldistortion
url: https://developer.apple.com/documentation/coregraphics/cgpatterntiling/constantspacingminimaldistortion
kind: case
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGPatternTiling.constantSpacingMinimalDistortion

*Case*

Pattern cells are spaced consistently. Thepattern cell may be distorted by as much as 1 device pixel whenthe pattern is painted.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
case constantSpacingMinimalDistortion
```

## See Also

### Constants

- [`CGPatternTiling.noDistortion`](nodistortion.md) — The pattern cell is not distorted when painted.The spacing between pattern cells may vary by as much as 1 devicepixel.
- [`CGPatternTiling.constantSpacing`](constantspacing.md) — Pattern cells are spaced consistently, as with [`CGPatternTiling.constantSpacingMinimalDistortion`](constantspacingminimaldistortion.md).The pattern cell may be distorted additionally to permit a moreefficient implementation.
