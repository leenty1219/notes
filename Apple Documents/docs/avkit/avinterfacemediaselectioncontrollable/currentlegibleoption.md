---
title: "currentLegibleOption"
path: /documentation/avkit/avinterfacemediaselectioncontrollable/currentlegibleoption
url: https://developer.apple.com/documentation/avkit/avinterfacemediaselectioncontrollable/currentlegibleoption
kind: property
module: AVKit
---

# currentLegibleOption

*Instance Property*

Currently selected subtitle or caption track. Setting this property controls text overlay presentation. This includes subtitles in different languages, closed captions, and forced narrative text. Set to nil to disable text display. Must be key-value observable.

```occ
@property (nonatomic, strong, readwrite, nullable) AVInterfaceMediaSelectionOptionSource * currentLegibleOption;
```
