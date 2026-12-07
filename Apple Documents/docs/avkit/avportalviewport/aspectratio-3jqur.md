---
title: "aspectRatio"
path: /documentation/avkit/avportalviewport/aspectratio-3jqur
url: https://developer.apple.com/documentation/avkit/avportalviewport/aspectratio-3jqur
kind: property
module: AVKit
platforms: "visionOS 27.0+"
---

# aspectRatio

*Instance Property*

The aspect ratio of the portal frame.

**Availability:** visionOS 27.0+

```occ
@property (nonatomic, strong, nullable) NSNumber * aspectRatio;
```

## Discussion

This value determines the width-to-height ratio of the portal frame. Common aspect ratios include:

- 1.78 (16:9) for standard widescreen content
- 2.35 or 2.39 for cinematic widescreen content
- 1.33 (4:3) for traditional content

When nil, the system defaults to a 16:9 (1.78) aspect ratio.

> **Important**
>
> The system may adjust values outside typical ranges to ensure a comfortable viewing experience.
