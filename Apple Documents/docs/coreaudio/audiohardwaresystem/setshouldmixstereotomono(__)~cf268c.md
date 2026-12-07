---
title: "setShouldMixStereoToMono(_:)"
path: /documentation/coreaudio/audiohardwaresystem/setshouldmixstereotomono(_:)
url: https://developer.apple.com/documentation/coreaudio/audiohardwaresystem/setshouldmixstereotomono(_:)
kind: method
module: Core Audio
platforms: "Mac Catalyst, macOS 15.0+"
---

# setShouldMixStereoToMono(_:)

*Instance Method*

Set the shouldMixStereoToMono property.

**Availability:** Mac Catalyst, macOS 15.0+

```swift
func setShouldMixStereoToMono(_ doMix: Bool) throws
```

## Parameters

- `doMix`: A Bool where a value of true indicates that devices should mix stereo signals down to mono.
