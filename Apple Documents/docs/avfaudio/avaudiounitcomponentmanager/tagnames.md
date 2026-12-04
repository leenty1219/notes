---
title: "tagNames"
path: /documentation/avfaudio/avaudiounitcomponentmanager/tagnames
url: https://developer.apple.com/documentation/avfaudio/avaudiounitcomponentmanager/tagnames
kind: property
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# tagNames

*Instance Property*

An array of all tags the audio unit associates with the current user, and the system tags the audio units define.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
var tagNames: [String] { get }
```

## See Also

### Getting Audio Unit tags

- [`standardLocalizedTagNames`](standardlocalizedtagnames.md) — An array of the localized standard system tags the audio units define.
