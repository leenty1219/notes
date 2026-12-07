---
title: "localizedStringsTableName"
path: /documentation/avfoundation/avplayerinterstitialeventcontroller/localizedstringstablename
url: https://developer.apple.com/documentation/avfoundation/avplayerinterstitialeventcontroller/localizedstringstablename
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# localizedStringsTableName

*Instance Property*

The name of the table in the bundle that contains the localized strings to be used by the AVPlayerInterstitialEventController.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
var localizedStringsTableName: String? { get set }
```

## Discussion

If the value of the property is nil, it will default to “Localizable”

## See Also

### Accessing strings

- [`localizedStringsBundle`](localizedstringsbundle.md) — The bundle that contains the localized strings to be used by the AVPlayerInterstitialEventController.
