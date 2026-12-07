---
title: "CIFilterProtocol"
path: /documentation/coreimage/cifilterprotocol
url: https://developer.apple.com/documentation/coreimage/cifilterprotocol
kind: protocol
module: Core Image
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS"
---

# CIFilterProtocol

*Protocol*

The properties you use to configure a Core Image filter.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS

```swift
protocol CIFilterProtocol
```

## Topics

### Instance Properties

- [`outputImage`](cifilterprotocol/outputimage.md) — A [`CIImage`](ciimage.md) object that encapsulates the operations configured in the filter.

### Type Methods

- [`customAttributes()`](cifilterprotocol/customattributes().md) — Returns a dictionary that contains key-value pairs that describe the filter.

## Relationships

### Inherited By

- [`CIAccordionFoldTransition`](ciaccordionfoldtransition.md) — The properties you use to configure an accordion fold transition filter.
- [`CIAffineClamp`](ciaffineclamp.md) — The properties you use to configure an affine clamp filter.
- [`CIAffineTile`](ciaffinetile.md) — The properties you use to configure an affine tile filter.
- [`CIAreaAverage`](ciareaaverage.md)
- [`CIAreaAverageMaximumRed`](ciareaaveragemaximumred.md) — The protocol for the Area Average and Maximum Red filter.
- [`CIAreaBoundsRed`](ciareaboundsred.md)
- [`CIAreaHistogram`](ciareahistogram.md)
- [`CIAreaLogarithmicHistogram`](ciarealogarithmichistogram.md)
- [`CIAreaMaximum`](ciareamaximum.md)
- [`CIAreaMaximumAlpha`](ciareamaximumalpha.md)
- [`CIAreaMinMax`](ciareaminmax.md)
- [`CIAreaMinMaxRed`](ciareaminmaxred.md)
- [`CIAreaMinimum`](ciareaminimum.md)
- [`CIAreaMinimumAlpha`](ciareaminimumalpha.md)
- [`CIAreaReductionFilter`](ciareareductionfilter.md)
- [`CIAttributedTextImageGenerator`](ciattributedtextimagegenerator.md) — The properties you use to configure an attributed-text image generator filter.
- [`CIAztecCodeGenerator`](ciazteccodegenerator.md) — The properties you use to configure an Aztec code generator filter.
- [`CIBarcodeGenerator`](cibarcodegenerator.md) — The properties you use to configure a barcode generator filter.
- [`CIBarsSwipeTransition`](cibarsswipetransition.md) — The properties you use to configure a bars swipe transition filter.
- [`CIBicubicScaleTransform`](cibicubicscaletransform.md) — The properties you use to configure a bicubic scale transform filter.
- [`CIBlendWithMask`](ciblendwithmask.md) — The properties you use to configure a blend with mask filter.
- [`CIBloom`](cibloom.md) — The properties you use to configure a bloom filter.
- [`CIBlurredRectangleGenerator`](ciblurredrectanglegenerator.md)
- [`CIBlurredRoundedRectangleGenerator`](ciblurredroundedrectanglegenerator.md) — The protocol for the Blurred Rounded Rectangle Generator filter.
- [`CIBokehBlur`](cibokehblur.md) — The properties you use to configure a bokeh blur filter.
- [`CIBoxBlur`](ciboxblur.md) — The properties you use to configure a box blur filter.
- [`CIBumpDistortion`](cibumpdistortion.md)
- [`CIBumpDistortionLinear`](cibumpdistortionlinear.md)
- [`CICMYKHalftone`](cicmykhalftone.md) — The properties you use to configure a CMYK halftone filter.
- [`CICannyEdgeDetector`](cicannyedgedetector.md)
- [`CICheckerboardGenerator`](cicheckerboardgenerator.md) — The properties you use to configure a checkerboard generator filter.
- [`CICircleSplashDistortion`](cicirclesplashdistortion.md)
- [`CICircularScreen`](cicircularscreen.md) — The properties you use to configure a circular screen filter.
- [`CICircularWrap`](cicircularwrap.md)
- [`CICode128BarcodeGenerator`](cicode128barcodegenerator.md) — The properties you use to configure a Code 128 barcode generator filter.
- [`CIColorAbsoluteDifference`](cicolorabsolutedifference.md)
- [`CIColorClamp`](cicolorclamp.md) — The properties you use to configure a color clamp filter.
- [`CIColorControls`](cicolorcontrols.md) — The properties you use to configure a color controls filter.
- [`CIColorCrossPolynomial`](cicolorcrosspolynomial.md) — The properties you use to configure a color cross-polynomial filter.
- [`CIColorCube`](cicolorcube.md) — The properties you use to configure a color cube filter.
- [`CIColorCubeWithColorSpace`](cicolorcubewithcolorspace.md) — The properties you use to configure a color cube with color space filter.
- [`CIColorCubesMixedWithMask`](cicolorcubesmixedwithmask.md) — The properties you use to configure a color cube mixed with mask filter.
- [`CIColorCurves`](cicolorcurves.md) — The properties you use to configure a color curves filter.
- [`CIColorInvert`](cicolorinvert.md) — The properties you use to configure a color invert filter.
- [`CIColorMap`](cicolormap.md) — The properties you use to configure a color map filter.
- [`CIColorMatrix`](cicolormatrix.md) — The properties you use to configure a color matrix filter.
- [`CIColorMonochrome`](cicolormonochrome.md) — The properties you use to configure a color monochrome filter.
- [`CIColorPolynomial`](cicolorpolynomial.md) — The properties you use to configure a color polynomial filter.
- [`CIColorPosterize`](cicolorposterize.md) — The properties you use to configure a color posterize filter.
- [`CIColorThreshold`](cicolorthreshold.md)
- [`CIColorThresholdOtsu`](cicolorthresholdotsu.md)
- [`CIColumnAverage`](cicolumnaverage.md)
- [`CIComicEffect`](cicomiceffect.md) — The properties you use to configure a comic effect filter.
- [`CICompositeOperation`](cicompositeoperation.md) — The properties you use to configure a composite operation filter.
- [`CIConvertLab`](ciconvertlab.md)
- [`CIConvolution`](ciconvolution.md) — The properties you use to configure a convolution filter.
- [`CICopyMachineTransition`](cicopymachinetransition.md) — The properties you use to configure a copy machine transition filter.
- [`CICoreMLModel`](cicoremlmodel.md) — The properties you use to configure a Core ML model filter.
- [`CICrystallize`](cicrystallize.md) — The properties you use to configure a crystalize filter.
- [`CIDepthOfField`](cidepthoffield.md) — The properties you use to configure a depth-of-field filter.
- [`CIDepthToDisparity`](cidepthtodisparity.md) — The properties you use to configure a depth-to-disparity filter.
- [`CIDiscBlur`](cidiscblur.md) — The properties you use to configure a disc blur filter.
- [`CIDisintegrateWithMaskTransition`](cidisintegratewithmasktransition.md) — The properties you use to configure a disintegrate-with-mask transition filter.
- [`CIDisparityToDepth`](cidisparitytodepth.md) — The properties you use to configure a disparity-to-depth filter.
- [`CIDisplacementDistortion`](cidisplacementdistortion.md)
- [`CIDissolveTransition`](cidissolvetransition.md) — The properties you use to configure a dissolve transition filter.
- [`CIDistanceGradientFromRedMask`](cidistancegradientfromredmask.md) — The protocol for the Distance Gradient From Red Mask filter.
- [`CIDither`](cidither.md) — The properties you use to configure a dither filter.
- [`CIDocumentEnhancer`](cidocumentenhancer.md) — The properties you use to configure a document enhancer filter.
- [`CIDotScreen`](cidotscreen.md) — The properties you use to configure a dot screen filter.
- [`CIDroste`](cidroste.md)
- [`CIEdgePreserveUpsample`](ciedgepreserveupsample.md) — The properties you use to configure an edge preserve upsample filter.
- [`CIEdgeWork`](ciedgework.md) — The properties you use to configure an edge-work filter.
- [`CIEdges`](ciedges.md) — The properties you use to configure an edges filter.
- [`CIEightfoldReflectedTile`](cieightfoldreflectedtile.md) — The properties you use to configure an eightfold reflected tile filter.
- [`CIExposureAdjust`](ciexposureadjust.md) — The properties you use to configure an exposure adjust filter.
- [`CIFalseColor`](cifalsecolor.md) — The properties you use to configure a false color filter.
- [`CIFlashTransition`](ciflashtransition.md) — The properties you use to configure a flash transition filter.
- [`CIFourCoordinateGeometryFilter`](cifourcoordinategeometryfilter.md) — The properties you use to configure a geometry adjustment filters that requires four coordinates.
- [`CIFourfoldReflectedTile`](cifourfoldreflectedtile.md) — The properties you use to configure a fourfold reflected tile filter.
- [`CIFourfoldRotatedTile`](cifourfoldrotatedtile.md) — The properties you use to configure a fourfold rotated tile filter.
- [`CIFourfoldTranslatedTile`](cifourfoldtranslatedtile.md) — The properties you use to configure a fourfold translated tile filter.
- [`CIGaborGradients`](cigaborgradients.md) — The properties you use to configure a Gabor gradients filter.
- [`CIGammaAdjust`](cigammaadjust.md) — The properties you use to configure a gamma adjust filter.
- [`CIGaussianBlur`](cigaussianblur.md) — The properties you use to configure a Gaussian blur filter.
- [`CIGaussianGradient`](cigaussiangradient.md) — The properties you use to configure a Gaussian gradient filter.
- [`CIGlassDistortion`](ciglassdistortion.md)
- [`CIGlassLozenge`](ciglasslozenge.md)
- [`CIGlideReflectedTile`](ciglidereflectedtile.md) — The properties you use to configure a glide reflected tile filter.
- [`CIGloom`](cigloom.md) — The properties you use to configure a gloom filter.
- [`CIHatchedScreen`](cihatchedscreen.md) — The properties you use to configure a hatched screen filter.
- [`CIHeightFieldFromMask`](ciheightfieldfrommask.md) — The properties you use to configure a height-field-from-mask filter.
- [`CIHexagonalPixellate`](cihexagonalpixellate.md) — The properties you use to configure a hexagonal pixellate filter.
- [`CIHighlightShadowAdjust`](cihighlightshadowadjust.md) — The properties you use to configure a highlight-shadow adjust filter.
- [`CIHistogramDisplay`](cihistogramdisplay.md)
- [`CIHoleDistortion`](ciholedistortion.md)
- [`CIHueAdjust`](cihueadjust.md) — The properties you use to configure a hue adjust filter.
- [`CIHueSaturationValueGradient`](cihuesaturationvaluegradient.md) — The properties you use to configure a hue-saturation-value gradient filter.
- [`CIKMeans`](cikmeans.md)
- [`CIKaleidoscope`](cikaleidoscope.md) — The properties you use to configure a kaleidoscope filter.
- [`CIKeystoneCorrectionCombined`](cikeystonecorrectioncombined.md) — The properties you use to configure a keystone correction combined filter.
- [`CIKeystoneCorrectionHorizontal`](cikeystonecorrectionhorizontal.md) — The properties you use to configure a keystone correction horizontal filter.
- [`CIKeystoneCorrectionVertical`](cikeystonecorrectionvertical.md) — The properties you use to configure a keystone correction vertical filter.
- [`CILabDeltaE`](cilabdeltae.md) — The properties you use to configure a Lab Delta E filter.
- [`CILanczosScaleTransform`](cilanczosscaletransform.md) — The properties you use to configure a Lanczos scale transform filter.
- [`CILenticularHaloGenerator`](cilenticularhalogenerator.md) — The properties you use to configure a lenticular halo generator filter.
- [`CILightTunnel`](cilighttunnel.md)
- [`CILineOverlay`](cilineoverlay.md) — The properties you use to configure a line overlay filter.
- [`CILineScreen`](cilinescreen.md) — The properties you use to configure a line screen filter.
- [`CILinearGradient`](cilineargradient.md) — The properties you use to configure a linear gradient filter.
- [`CILinearToSRGBToneCurve`](cilineartosrgbtonecurve.md) — The properties you use to configure a linear-to-sRGB filter.
- [`CIMaskToAlpha`](cimasktoalpha.md) — The properties you use to configure a mask-to-alpha filter.
- [`CIMaskedVariableBlur`](cimaskedvariableblur.md) — The properties you use to configure a masked variable blur filter.
- [`CIMaximumComponent`](cimaximumcomponent.md) — The properties you use to configure a maximum component filter.
- [`CIMaximumScaleTransform`](cimaximumscaletransform.md)
- [`CIMedian`](cimedian.md) — The properties you use to configure a median filter.
- [`CIMeshGenerator`](cimeshgenerator.md) — The properties you use to configure a mesh generator filter.
- [`CIMinimumComponent`](ciminimumcomponent.md) — The properties you use to configure a minimum component filter.
- [`CIMix`](cimix.md) — The properties you use to configure a mix filter.
- [`CIModTransition`](cimodtransition.md) — The properties you use to configure a mod transition filter.
- [`CIMorphologyGradient`](cimorphologygradient.md) — The properties you use to configure a morphology gradient filter.
- [`CIMorphologyMaximum`](cimorphologymaximum.md) — The properties you use to configure a morphology maximum filter.
- [`CIMorphologyMinimum`](cimorphologyminimum.md) — The properties you use to configure a morphology minimum filter.
- [`CIMorphologyRectangleMaximum`](cimorphologyrectanglemaximum.md) — The properties you use to configure a morphology rectangle maximum filter.
- [`CIMorphologyRectangleMinimum`](cimorphologyrectangleminimum.md) — The properties you use to configure a morphology rectangle minimum filter.
- [`CIMotionBlur`](cimotionblur.md) — The properties you use to configure a motion blur filter.
- [`CINinePartStretched`](cininepartstretched.md)
- [`CINinePartTiled`](cinineparttiled.md)
- [`CINoiseReduction`](cinoisereduction.md) — The properties you use to configure a noise reduction filter.
- [`CIOpTile`](cioptile.md) — The properties you use to configure an optical tile filter.
- [`CIPDF417BarcodeGenerator`](cipdf417barcodegenerator.md) — The properties you use to configure a PDF417 barcode generator filter.
- [`CIPageCurlTransition`](cipagecurltransition.md) — The properties you use to configure a page curl transition filter.
- [`CIPageCurlWithShadowTransition`](cipagecurlwithshadowtransition.md) — The properties you use to configure a page-curl-with-shadow transition filter.
- [`CIPaletteCentroid`](cipalettecentroid.md) — The properties you use to configure a palette centroid filter.
- [`CIPalettize`](cipalettize.md) — The properties you use to configure a palettize filter.
- [`CIParallelogramTile`](ciparallelogramtile.md) — The properties you use to configure a parallelogram tile filter.
- [`CIPersonSegmentation`](cipersonsegmentation.md)
- [`CIPerspectiveCorrection`](ciperspectivecorrection.md) — The properties you use to configure a perspective correction filter.
- [`CIPerspectiveRotate`](ciperspectiverotate.md) — The properties you use to configure a perspective rotate filter.
- [`CIPerspectiveTile`](ciperspectivetile.md) — The properties you use to configure a perspective tile filter.
- [`CIPerspectiveTransform`](ciperspectivetransform.md) — The properties you use to configure a perspective transform filter.
- [`CIPerspectiveTransformWithExtent`](ciperspectivetransformwithextent.md) — The properties you use to configure a perspective transform with extent filter.
- [`CIPhotoEffect`](ciphotoeffect.md) — The properties you use to configure a photo-effect filter.
- [`CIPinchDistortion`](cipinchdistortion.md)
- [`CIPixellate`](cipixellate.md) — The properties you use to configure a pixellate filter.
- [`CIPointillize`](cipointillize.md) — The properties you use to configure a pointillize filter.
- [`CIQRCodeGenerator`](ciqrcodegenerator.md) — The properties you use to configure a QR code generator filter.
- [`CIRadialGradient`](ciradialgradient.md) — The properties you use to configure a radial gradient filter.
- [`CIRandomGenerator`](cirandomgenerator.md) — The properties you use to configure a random generator filter.
- [`CIRippleTransition`](cirippletransition.md) — The properties you use to configure a ripple transition filter.
- [`CIRoundedQRCodeGenerator`](ciroundedqrcodegenerator.md) — The protocol for the Rounded QR Code Generator filter.
- [`CIRoundedRectangleGenerator`](ciroundedrectanglegenerator.md) — The properties you use to configure a rounded rectangle generator filter.
- [`CIRoundedRectangleStrokeGenerator`](ciroundedrectanglestrokegenerator.md)
- [`CIRowAverage`](cirowaverage.md)
- [`CISRGBToneCurveToLinear`](cisrgbtonecurvetolinear.md) — The properties you use to configure an sRGB-to-linear filter.
- [`CISaliencyMap`](cisaliencymap.md) — The properties you use to configure a saliency map filter.
- [`CISepiaTone`](cisepiatone.md) — The properties you use to configure a sepia-tone filter.
- [`CIShadedMaterial`](cishadedmaterial.md) — The properties you use to configure a shaded material filter.
- [`CISharpenLuminance`](cisharpenluminance.md) — The properties you use to configure a sharpen luminance filter.
- [`CISignedDistanceGradientFromRedMask`](cisigneddistancegradientfromredmask.md) — The protocol for the Signed Distance Gradient From Red Mask filter.
- [`CISixfoldReflectedTile`](cisixfoldreflectedtile.md) — The properties you use to configure a sixfold reflected tile filter.
- [`CISixfoldRotatedTile`](cisixfoldrotatedtile.md) — The properties you use to configure a sixfold rotated tile filter.
- [`CISmoothLinearGradient`](cismoothlineargradient.md) — The properties you use to configure a smooth linear gradient filter.
- [`CISobelGradients`](cisobelgradients.md)
- [`CISpotColor`](cispotcolor.md) — The properties you use to configure a spot color filter.
- [`CISpotLight`](cispotlight.md) — The properties you use to configure a spotlight filter.
- [`CIStarShineGenerator`](cistarshinegenerator.md) — The properties you use to configure a star-shine generator filter.
- [`CIStraighten`](cistraighten.md) — The properties you use to configure a straighten filter.
- [`CIStretchCrop`](cistretchcrop.md)
- [`CIStripesGenerator`](cistripesgenerator.md) — The properties you use to configure a stripes generator filter.
- [`CISunbeamsGenerator`](cisunbeamsgenerator.md) — The properties you use to configure a sunbeams generator filter.
- [`CISwipeTransition`](ciswipetransition.md) — The properties you use to configure a swipe transition filter.
- [`CISystemToneMap`](cisystemtonemap.md) — The protocol for the System Tone Map filter.
- [`CITemperatureAndTint`](citemperatureandtint.md) — The properties you use to configure a temperature and tint filter.
- [`CITextImageGenerator`](citextimagegenerator.md) — The properties you use to configure a text image generator filter.
- [`CIThermal`](cithermal.md) — The properties you use to configure a thermal filter.
- [`CIToneCurve`](citonecurve.md) — The properties you use to configure a tone curve filter.
- [`CIToneMapHeadroom`](citonemapheadroom.md)
- [`CITorusLensDistortion`](citoruslensdistortion.md)
- [`CITransitionFilter`](citransitionfilter.md) — The properties you use to configure a transition filter.
- [`CITriangleKaleidoscope`](citrianglekaleidoscope.md) — The properties you use to configure a triangle kaleidoscope filter.
- [`CITriangleTile`](citriangletile.md) — The properties you use to configure a triangle tile filter.
- [`CITwelvefoldReflectedTile`](citwelvefoldreflectedtile.md) — The properties you use to configure a twelvefold reflected tile filter.
- [`CITwirlDistortion`](citwirldistortion.md)
- [`CIUnsharpMask`](ciunsharpmask.md) — The properties you use to configure an unsharp mask filter.
- [`CIVibrance`](civibrance.md) — The properties you use to configure a vibrance filter.
- [`CIVignette`](civignette.md) — The properties you use to configure a vignette filter.
- [`CIVignetteEffect`](civignetteeffect.md) — The properties you use to configure a vignette-effect filter.
- [`CIVortexDistortion`](civortexdistortion.md)
- [`CIWhitePointAdjust`](ciwhitepointadjust.md) — The properties you use to configure a white-point adjust filter.
- [`CIXRay`](cixray.md) — The properties you use to configure an X-ray filter.
- [`CIZoomBlur`](cizoomblur.md) — The properties you use to configure a zoom blur filter.

## See Also

### Configuring type-safe filters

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
- [Stylizing Filters](stylizing-filters.md) — Create stylized versions of images by applying effects including pixelation and line overlays.
- [Tile Effect Filters](tile-effect-filters.md) — Produce tiled images from source images.
- [Transition Filters](transition-filters.md) — Transition between two images by using effects including page curl and swipe.
