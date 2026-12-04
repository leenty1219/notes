---
title: "extendedLanguageTag"
path: /documentation/avkit/avinterfacemediaselectionoptionsource/extendedlanguagetag
url: https://developer.apple.com/documentation/avkit/avinterfacemediaselectionoptionsource/extendedlanguagetag
kind: property
module: AVKit
---

# extendedLanguageTag

*Instance Property*

IETF BCP 47 language identifier (e.g., “en-US”, “es-419”, “zh-Hans-CN”) indicating the primary language and locale of this option. This standardized tag provides detailed language information including region, script, and variants. May be empty for language-neutral content such as music-only audio tracks, sound effects, or visual-only subtitles without spoken content.

```occ
@property (nonatomic, copy, readonly, nullable) NSString * extendedLanguageTag;
```
