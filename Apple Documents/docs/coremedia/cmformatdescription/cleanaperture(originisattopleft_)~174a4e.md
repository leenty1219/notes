---
title: "cleanAperture(originIsAtTopLeft:)"
path: /documentation/coremedia/cmformatdescription/cleanaperture(originisattopleft:)
url: https://developer.apple.com/documentation/coremedia/cmformatdescription/cleanaperture(originisattopleft:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# cleanAperture(originIsAtTopLeft:)

*Instance Method*

Returns the clean aperture.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func cleanAperture(originIsAtTopLeft: Bool) -> CGRect
```

## Parameters

- `originIsAtTopLeft`: If `true`, the origin begins at the top-left corner of the rectangle instead of the bottom-left.

## See Also

### Working with Video Descriptions

- [`matchesImageBuffer(_:)`](matchesimagebuffer(__)~02c198.md) — Returns a Boolean value that indicates whether the format description matches an image buffer.
- [`presentationDimensions(usePixelAspectRatio:useCleanAperture:)`](presentationdimensions(usepixelaspectratio_usecleanaperture_)~25be5a.md) — Returns the dimensions to take the pixel aspect ratio or clean aperture into account.
