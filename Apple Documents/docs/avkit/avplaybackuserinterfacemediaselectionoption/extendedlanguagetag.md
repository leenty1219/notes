---
title: "extendedLanguageTag"
path: /documentation/avkit/avplaybackuserinterfacemediaselectionoption/extendedlanguagetag
url: https://developer.apple.com/documentation/avkit/avplaybackuserinterfacemediaselectionoption/extendedlanguagetag
kind: property
module: AVKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+"
---

# extendedLanguageTag

*Instance Property*

IETF BCP 47 language identifier (e.g., “en-US”, “es-419”, “zh-Hans-CN”) indicating the primary language and locale of this option. This standardized tag provides detailed language information including region, script, and variants. May be empty for language-neutral content such as music-only audio tracks, sound effects, or visual-only subtitles without spoken content.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+

```occ
@property (nonatomic, copy, readonly, nullable) NSString * extendedLanguageTag;
```
