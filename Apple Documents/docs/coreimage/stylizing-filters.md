---
title: "Stylizing Filters"
path: /documentation/coreimage/stylizing-filters
url: https://developer.apple.com/documentation/coreimage/stylizing-filters
kind: collectionGroup
module: Core Image
---

# Stylizing Filters

*API Collection*

Create stylized versions of images by applying effects including pixelation and line overlays.

## Topics

### Filters

- [`blendWithAlphaMask()`](cifilter-swift.class/blendwithalphamask().md) — Blends two images by using an alpha mask image.
- [`blendWithBlueMask()`](cifilter-swift.class/blendwithbluemask().md) — Blends two images by using a blue mask image.
- [`blendWithMask()`](cifilter-swift.class/blendwithmask().md) — Blends two images by using a mask image.
- [`blendWithRedMask()`](cifilter-swift.class/blendwithredmask().md) — Blends two images by using a red mask image.
- [`bloom()`](cifilter-swift.class/bloom().md) — Adjusts an image’s colors by applying a blur effect.
- [`cannyEdgeDetector()`](cifilter-swift.class/cannyedgedetector().md) — Applies the Canny edge-detection algorithm to an image.
- [`comicEffect()`](cifilter-swift.class/comiceffect().md) — Creates an image with a comic book effect.
- [`coreMLModel()`](cifilter-swift.class/coremlmodel().md) — Filters an image with a Core ML model.
- [`crystallize()`](cifilter-swift.class/crystallize().md) — Creates an image made with a series of colorful polygons.
- [`depthOfField()`](cifilter-swift.class/depthoffield().md) — Simulates a depth of field effect.
- [`edges()`](cifilter-swift.class/edges().md) — Hilghlights edges of objects found within an image.
- [`edgeWork()`](cifilter-swift.class/edgework().md) — Produces a black-and-white image that looks similar to a woodblock print.
- [`gaborGradients()`](cifilter-swift.class/gaborgradients().md) — Highlights textures in an image.
- [`gloom()`](cifilter-swift.class/gloom().md) — Adjusts an image’s color by applying a gloom filter.
- [`heightFieldFromMask()`](cifilter-swift.class/heightfieldfrommask().md) — Creates a realistic shaded height-field image.
- [`hexagonalPixellate()`](cifilter-swift.class/hexagonalpixellate().md) — Creates an image made of a series of colorful hexagons.
- [`highlightShadowAdjust()`](cifilter-swift.class/highlightshadowadjust().md) — Adjusts the highlights of colors to reduce shadows.
- [`lineOverlay()`](cifilter-swift.class/lineoverlay().md) — Creates an image that resembles a sketch of the outlines of objects.
- [`mix()`](cifilter-swift.class/mix().md) — Blends two images together.
- [`personSegmentation()`](cifilter-swift.class/personsegmentation().md) — Creates a mask where red pixels indicate areas of the image that are likely to contain a person.
- [`pixellate()`](cifilter-swift.class/pixellate().md) — Enlarges the colors of the pixels to create a blurred effect.
- [`pointillize()`](cifilter-swift.class/pointillize().md) — Applies a pointillize effect to an image.
- [`saliencyMap()`](cifilter-swift.class/saliencymap().md) — Creates a saliency map from an image.
- [`shadedMaterial()`](cifilter-swift.class/shadedmaterial().md) — Creates a shaded image from a height-field image.
- [`sobelGradients()`](cifilter-swift.class/sobelgradients().md) — Calculates the Sobel gradients for an image.
- [`spotColor()`](cifilter-swift.class/spotcolor().md) — Replaces colors of an image with specifed colors.
- [`spotLight()`](cifilter-swift.class/spotlight().md) — Highlights a definined area of the image.
- [`cannyEdgeDetector()`](cifilter-swift.class/cannyedgedetector().md) — Applies the Canny edge-detection algorithm to an image.

### Protocols

- [`CIBlendWithMask`](ciblendwithmask.md) — The properties you use to configure a blend with mask filter.
- [`CIBloom`](cibloom.md) — The properties you use to configure a bloom filter.
- [`CICannyEdgeDetector`](cicannyedgedetector.md)
- [`CIComicEffect`](cicomiceffect.md) — The properties you use to configure a comic effect filter.
- [`CICoreMLModel`](cicoremlmodel.md) — The properties you use to configure a Core ML model filter.
- [`CICrystallize`](cicrystallize.md) — The properties you use to configure a crystalize filter.
- [`CIDepthOfField`](cidepthoffield.md) — The properties you use to configure a depth-of-field filter.
- [`CIEdgeWork`](ciedgework.md) — The properties you use to configure an edge-work filter.
- [`CIEdges`](ciedges.md) — The properties you use to configure an edges filter.
- [`CIGaborGradients`](cigaborgradients.md) — The properties you use to configure a Gabor gradients filter.
- [`CIGloom`](cigloom.md) — The properties you use to configure a gloom filter.
- [`CIHeightFieldFromMask`](ciheightfieldfrommask.md) — The properties you use to configure a height-field-from-mask filter.
- [`CIHexagonalPixellate`](cihexagonalpixellate.md) — The properties you use to configure a hexagonal pixellate filter.
- [`CIHighlightShadowAdjust`](cihighlightshadowadjust.md) — The properties you use to configure a highlight-shadow adjust filter.
- [`CILineOverlay`](cilineoverlay.md) — The properties you use to configure a line overlay filter.
- [`CIMix`](cimix.md) — The properties you use to configure a mix filter.
- [`CIPersonSegmentation`](cipersonsegmentation.md)
- [`CIPixellate`](cipixellate.md) — The properties you use to configure a pixellate filter.
- [`CIPointillize`](cipointillize.md) — The properties you use to configure a pointillize filter.
- [`CISaliencyMap`](cisaliencymap.md) — The properties you use to configure a saliency map filter.
- [`CIShadedMaterial`](cishadedmaterial.md) — The properties you use to configure a shaded material filter.
- [`CISobelGradients`](cisobelgradients.md)
- [`CISpotColor`](cispotcolor.md) — The properties you use to configure a spot color filter.
- [`CISpotLight`](cispotlight.md) — The properties you use to configure a spotlight filter.

## See Also

### Filter Catalog

- [Blur Filters](blur-filters.md) — Apply blurs, simulate motion and zoom effects, reduce noise, and erode and dilate image regions.
- [Color Adjustment Filters](color-adjustment-filters.md) — Apply color transformations, including exposure, hue, and tint adjustments.
- [Color Effect Filters](color-effect-filters.md) — Apply color effects, including photo effects, dithering, and color maps.
- [Composite Operations](composite-operations.md) — Composite images by using a range of blend modes and compositing operators.
- [Convolution Filters](convolution-filters.md) — Produce effects such as blurring, sharpening, edge detection, translation, and embossing.
- [Distortion Filters](distortion-filters.md) — Apply distortion to images.
- [Generator Filters](generator-filters.md) — Generate barcode, geometric, and special-effect images.
- [Geometry Adjustment Filters](geometry-adjustment-filters.md) — Translate, scale, and rotate images in 2D and 3D.
- [Gradient Filters](gradient-filters.md) — Generate linear and radial gradients.
- [Halftone Effect Filters](halftone-effect-filters.md) — Simulate monochrome and CMYK halftone screens.
- [Reduction Filters](reduction-filters.md) — Create statistical information about an image.
- [Sharpening Filters](sharpening-filters.md) — Apply sharpening to images.
- [Tile Effect Filters](tile-effect-filters.md) — Produce tiled images from source images.
- [Transition Filters](transition-filters.md) — Transition between two images by using effects including page curl and swipe.
