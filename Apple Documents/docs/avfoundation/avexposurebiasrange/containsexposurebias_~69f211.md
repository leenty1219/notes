---
title: "containsExposureBias:"
path: /documentation/avfoundation/avexposurebiasrange/containsexposurebias:
url: https://developer.apple.com/documentation/avfoundation/avexposurebiasrange/containsexposurebias:
kind: method
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+"
---

# containsExposureBias:

*Instance Method*

Determines whether the range contains the specified exposure bias.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+

```occ
- (BOOL) containsExposureBias:(float) exposureBias;
```

## Parameters

- `exposureBias`: The exposure bias to test, in EV units.

## Return Value

`true` if the range contains the exposure bias; otherwise, `false`.

## See Also

### Inspecting the exposure bias range

- [`minExposureBias`](minexposurebias.md) — The minimum exposure bias in EV units that this range supports.
- [`maxExposureBias`](maxexposurebias.md) — The maximum exposure bias in EV units that this range supports.
