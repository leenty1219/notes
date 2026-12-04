---
title: "shouldMixStereoToMono"
path: /documentation/coreaudio/audiohardwaresystem/shouldmixstereotomono
url: https://developer.apple.com/documentation/coreaudio/audiohardwaresystem/shouldmixstereotomono
kind: property
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# shouldMixStereoToMono

*Instance Property*

A Bool where a value of true indicates that devices should mix stereo signals down to mono.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
var shouldMixStereoToMono: Bool { get throws }
```

## Discussion

The two channels on the device that comprise the stereo signal are defined on the AudioHardwareDevice by preferredChannelsForStereo.
