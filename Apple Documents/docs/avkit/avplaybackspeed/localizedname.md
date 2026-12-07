---
title: "localizedName"
path: /documentation/avkit/avplaybackspeed/localizedname
url: https://developer.apple.com/documentation/avkit/avplaybackspeed/localizedname
kind: property
module: AVKit
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# localizedName

*Instance Property*

A localized name for a speed that’s suitable for display in a user interface.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
var localizedName: String { get }
```

## Discussion

Use this value to represent the speed in a user interface where space allows. Use the [`localizedNumericName`](localizednumericname.md) where limited space is available.

## See Also

### Inspecting speed details

- [`rate`](rate.md) — The playback rate to use when you select this speed.
- [`localizedNumericName`](localizednumericname.md) — A localized numeric name for a speed that’s suitable for display in a user interface.
