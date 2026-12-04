---
title: "formatDescriptionReplacements"
path: /documentation/avfoundation/avcompositiontrack/formatdescriptionreplacements
url: https://developer.apple.com/documentation/avfoundation/avcompositiontrack/formatdescriptionreplacements
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# formatDescriptionReplacements

*Instance Property*

The replacement format descriptions.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var formatDescriptionReplacements: [AVCompositionTrackFormatDescriptionReplacement] { get }
```

## Discussion

The property’s values specify an original and a replacement format description, as set in a previous call to [`replaceFormatDescription(_:with:)`](../avmutablecompositiontrack/replaceformatdescription(__with_)~007875.md).

## See Also

### Managing format descriptions

- [`formatDescriptions`](formatdescriptions.md) — The format descriptions of the media samples that a track references.
- [`AVCompositionTrackFormatDescriptionReplacement`](../avcompositiontrackformatdescriptionreplacement.md) — An object that represents a format description and its replacement.
