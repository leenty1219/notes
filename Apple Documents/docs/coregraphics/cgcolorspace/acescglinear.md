---
title: "acescgLinear"
path: /documentation/coregraphics/cgcolorspace/acescglinear
url: https://developer.apple.com/documentation/coregraphics/cgcolorspace/acescglinear
kind: property
module: Core Graphics
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# acescgLinear

*Type Property*

The ACEScg color space.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class let acescgLinear: CFString
```

## Discussion

For more information, see “ACEScg—A Working Space for CGI Render and Compositing”, Version 1.0.1, Academy of Motion Picture Arts and Sciences ([http://www.oscars.org/science-technology/sci-tech-projects/aces](http://www.oscars.org/science-technology/sci-tech-projects/aces)).

## See Also

### Accessing System-Defined Color Spaces

- [`displayP3`](displayp3.md) — The Display P3 color space, created by Apple.
- [`displayP3_HLG`](displayp3_hlg.md) — The Display P3 color space, using the HLG transfer function.
- [`displayP3_PQ_EOTF`](displayp3_pq_eotf.md) — The Display P3 color space, using the PQ transfer function. *(deprecated)*
- [`extendedLinearDisplayP3`](extendedlineardisplayp3.md) — The Display P3 color space with a linear transfer function and extended-range values.
- [`sRGB`](srgb.md) — The standard Red Green Blue (sRGB) color space.
- [`linearSRGB`](linearsrgb.md) — The sRGB color space with a linear transfer function.
- [`extendedSRGB`](extendedsrgb.md) — The extended sRGB color space.
- [`extendedLinearSRGB`](extendedlinearsrgb.md) — The sRGB color space with a linear transfer function and extended-range values.
- [`genericGrayGamma2_2`](genericgraygamma2_2.md) — The generic gray color space that has an exponential transfer function with a power of 2.2.
- [`extendedGray`](extendedgray.md) — The extended gray color space.
- [`linearGray`](lineargray.md) — The gray color space using a linear transfer function.
- [`extendedLinearGray`](extendedlineargray.md) — The extended gray color space with a linear transfer function.
- [`genericCMYK`](genericcmyk.md) — The generic CMYK color space.
- [`genericRGBLinear`](genericrgblinear.md) — The generic RGB color space with a linear transfer function.
- [`genericXYZ`](genericxyz.md) — The XYZ color space, as defined by the CIE 1931 standard.
