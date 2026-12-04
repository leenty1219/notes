---
title: "presentationDimensions(usePixelAspectRatio:useCleanAperture:)"
path: /documentation/coremedia/cmformatdescription/presentationdimensions(usepixelaspectratio:usecleanaperture:)
url: https://developer.apple.com/documentation/coremedia/cmformatdescription/presentationdimensions(usepixelaspectratio:usecleanaperture:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# presentationDimensions(usePixelAspectRatio:useCleanAperture:)

*Instance Method*

Returns the dimensions to take the pixel aspect ratio or clean aperture into account.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func presentationDimensions(usePixelAspectRatio: Bool = true, useCleanAperture: Bool = true) -> CGSize
```

## Parameters

- `usePixelAspectRatio`: If `true`, the function computes the dimensions maintaining the pixel aspect ratio.
- `useCleanAperture`: If `true`, the function computes the dimensions using the clean aperture.

## See Also

### Working with Video Descriptions

- [`cleanAperture(originIsAtTopLeft:)`](cleanaperture(originisattopleft_)~174a4e.md) — Returns the clean aperture.
- [`matchesImageBuffer(_:)`](matchesimagebuffer(__)~02c198.md) — Returns a Boolean value that indicates whether the format description matches an image buffer.
