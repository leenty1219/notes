---
title: "makeNowPlayingInfoLanguageOption()"
path: /documentation/avfoundation/avmediaselectionoption/makenowplayinginfolanguageoption()
url: https://developer.apple.com/documentation/avfoundation/avmediaselectionoption/makenowplayinginfolanguageoption()
kind: method
module: AVFoundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# makeNowPlayingInfoLanguageOption()

*Instance Method*

Creates a language option for a media selection option.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func makeNowPlayingInfoLanguageOption() -> MPNowPlayingInfoLanguageOption?
```

## Return Value

A new language option, or `nil` if the media selection option isn’t an audible or legible option.
