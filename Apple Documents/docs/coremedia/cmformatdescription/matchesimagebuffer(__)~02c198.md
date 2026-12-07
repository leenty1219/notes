---
title: "matchesImageBuffer(_:)"
path: /documentation/coremedia/cmformatdescription/matchesimagebuffer(_:)
url: https://developer.apple.com/documentation/coremedia/cmformatdescription/matchesimagebuffer(_:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# matchesImageBuffer(_:)

*Instance Method*

Returns a Boolean value that indicates whether the format description matches an image buffer.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func matchesImageBuffer(_ imageBuffer: CVImageBuffer) -> Bool
```

## Parameters

- `imageBuffer`: The image buffer to validate against.

## See Also

### Working with Video Descriptions

- [`cleanAperture(originIsAtTopLeft:)`](cleanaperture(originisattopleft_)~174a4e.md) — Returns the clean aperture.
- [`presentationDimensions(usePixelAspectRatio:useCleanAperture:)`](presentationdimensions(usepixelaspectratio_usecleanaperture_)~25be5a.md) — Returns the dimensions to take the pixel aspect ratio or clean aperture into account.
