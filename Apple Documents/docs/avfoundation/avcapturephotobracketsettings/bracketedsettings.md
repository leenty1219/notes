---
title: "bracketedSettings"
path: /documentation/avfoundation/avcapturephotobracketsettings/bracketedsettings
url: https://developer.apple.com/documentation/avfoundation/avcapturephotobracketsettings/bracketedsettings
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# bracketedSettings

*Instance Property*

An array describing the number of and settings for images to produce in a bracketed capture.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var bracketedSettings: [AVCaptureBracketedStillImageSettings] { get }
```

## Discussion

This array is read-only. You provide this array of bracket settings when creating a settings object with the `init(format:rawPixelFormatType:bracketedSettings:)` initializer.

## See Also

### Working with bracketed settings

- [`isLensStabilizationEnabled`](islensstabilizationenabled.md) — A Boolean value that specifies whether to stabilize the lens for the duration of the bracketed capture.
