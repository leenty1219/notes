---
title: "replaceFormatDescription(_:with:)"
path: /documentation/avfoundation/avmutablemovietrack/replaceformatdescription(_:with:)
url: https://developer.apple.com/documentation/avfoundation/avmutablemovietrack/replaceformatdescription(_:with:)
kind: method
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+, watchOS 6.0+"
---

# replaceFormatDescription(_:with:)

*Instance Method*

Replaces the track’s format description with a new format description.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+, watchOS 6.0+

```swift
func replaceFormatDescription(_ formatDescription: CMFormatDescription, with newFormatDescription: CMFormatDescription)
```

## Parameters

- `formatDescription`: The [`CMFormatDescription`](../../coremedia/cmformatdescription.md) object to be replaced.
- `newFormatDescription`: The [`CMFormatDescription`](../../coremedia/cmformatdescription.md) object to replacing the specified format description.

## Discussion

Use this method to change a track’s format descriptions, such as adding format description extensions to a format description or changing the audio channel layout of an audio track. Format description can have extensions of type [`kCMFormatDescriptionExtension_VerbatimSampleDescription`](../../coremedia/kcmformatdescriptionextension_verbatimsampledescription.md) and [`kCMFormatDescriptionExtension_VerbatimISOSampleEntry`](../../coremedia/kcmformatdescriptionextension_verbatimisosampleentry.md). If you modify a copy of a format description, delete those extensions from the copy or your changes might be ignored.

## See Also

### Changing format descriptions

- [`formatDescriptions`](formatdescriptions.md) — The format descriptions of the media samples that a track references.
