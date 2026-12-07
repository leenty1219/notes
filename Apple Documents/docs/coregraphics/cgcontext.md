---
title: "CGContext"
path: /documentation/coregraphics/cgcontext
url: https://developer.apple.com/documentation/coregraphics/cgcontext
kind: class
module: Core Graphics
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CGContext

*Class*

A Quartz 2D drawing environment.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
class CGContext
```

## Overview

A `CGContext` instance represents a Quartz 2D drawing destination. A graphics context contains drawing parameters and all device-specific information needed to render the paint on a page to the destination, whether the destination is a window in an application, a bitmap image, a PDF document, or a printer.

## Topics

### Creating Bitmap Graphics Contexts

- [`CGBitmapContextReleaseDataCallback`](cgbitmapcontextreleasedatacallback.md) — A callback function used to release data associate with the bitmap context.

### Creating PDF Graphics Contexts

- [`init(_:mediaBox:_:)`](cgcontext/init(__mediabox___)~b5f5cd.md) — Creates a URL-based PDF graphics context.
- [`init(consumer:mediaBox:_:)`](cgcontext/init(consumer_mediabox___)~94d31f.md) — Creates a PDF graphics context.
- [Auxiliary Dictionary Keys](auxiliary-dictionary-keys.md) — Keys for the auxiliary info dictionary you specify when creating a PDF context.

### Converting Between Coordinate Spaces

- [`userSpaceToDeviceSpaceTransform`](cgcontext/userspacetodevicespacetransform.md) — Returns an affine transform that maps user space coordinates to device space coordinates.
- [`convertToDeviceSpace(_:)`](cgcontext/converttodevicespace(__)-53m7u~fc6e84.md) — Returns a point that is transformed from user space coordinates to device space coordinates.
- [`convertToUserSpace(_:)`](cgcontext/converttouserspace(__)-3mtg3~d12b0d.md) — Returns a point that is transformed from device space coordinates to user space coordinates.
- [`convertToDeviceSpace(_:)`](cgcontext/converttodevicespace(__)-91x5g~d9b91e.md) — Returns a rectangle that is transformed from user space coordinate to device space coordinates.
- [`convertToUserSpace(_:)`](cgcontext/converttouserspace(__)-1hk5r~926a8d.md) — Returns a rectangle that is transformed from device space coordinate to user space coordinates.
- [`convertToDeviceSpace(_:)`](cgcontext/converttodevicespace(__)-224h2~4069d0.md) — Returns a size that is transformed from user space coordinates to device space coordinates.
- [`convertToUserSpace(_:)`](cgcontext/converttouserspace(__)-693ur~bac744.md) — Returns a size that is transformed from device space coordinates to user space coordinates.

### Constructing a Current Graphics Path

- [`beginPath()`](cgcontext/beginpath().md) — Creates a new empty path in a graphics context.
- [`move(to:)`](cgcontext/move(to_)~bed8a5.md) — Begins a new subpath at the specified point.
- [`addLine(to:)`](cgcontext/addline(to_)~baa205.md) — Appends a straight line segment from the current point to the specified point.
- [`addLines(between:)`](cgcontext/addlines(between_)~f59893.md) — Adds a sequence of connected straight-line segments to the current path.
- [`addRect(_:)`](cgcontext/addrect(__)~337726.md) — Adds a rectangular path to the current path.
- [`addRects(_:)`](cgcontext/addrects(__)~e9f7f6.md) — Adds a set of rectangular paths to the current path.
- [`addEllipse(in:)`](cgcontext/addellipse(in_)~bcf7e8.md) — Adds an ellipse that fits inside the specified rectangle.
- [`addArc(center:radius:startAngle:endAngle:clockwise:)`](cgcontext/addarc(center_radius_startangle_endangle_clockwise_)~214a0e.md) — Adds an arc of a circle to the current path, specified with a radius and angles.
- [`addArc(tangent1End:tangent2End:radius:)`](cgcontext/addarc(tangent1end_tangent2end_radius_)~22406f.md) — Adds an arc of a circle to the current path, specified with a radius and two tangent lines.
- [`addCurve(to:control1:control2:)`](cgcontext/addcurve(to_control1_control2_)~17d064.md) — Adds a cubic Bézier curve to the current path, with the specified end point and control points.
- [`addQuadCurve(to:control:)`](cgcontext/addquadcurve(to_control_)~1a0943.md) — Adds a quadratic Bézier curve to the current path, with the specified end point and control point.
- [`addPath(_:)`](cgcontext/addpath(__)~47b8b4.md) — Adds a previously created path object to the current path in a graphics context.
- [`closePath()`](cgcontext/closepath().md) — Closes and terminates the current path’s subpath.
- [`path`](cgcontext/path.md) — Returns a path object built from the current path information in a graphics context.
- [`replacePathWithStrokedPath()`](cgcontext/replacepathwithstrokedpath().md) — Replaces the path in the graphics context with the stroked version of the path.

### Examining the Current Graphics Path

- [`boundingBoxOfPath`](cgcontext/boundingboxofpath.md) — Returns the smallest rectangle that contains the current path.
- [`currentPointOfPath`](cgcontext/currentpointofpath.md) — Returns the current point in a non-empty path.
- [`isPathEmpty`](cgcontext/ispathempty.md) — Indicates whether the current path contains any subpaths.
- [`pathContains(_:mode:)`](cgcontext/pathcontains(__mode_)~c8ef86.md) — Checks to see whether the specified point is contained in the current path.

### Drawing the Current Graphics Path

- [`drawPath(using:)`](cgcontext/drawpath(using_)~57146a.md) — Draws the current path using the provided drawing mode.
- [`CGPathDrawingMode`](cgpathdrawingmode.md) — Options for rendering a path.
- [`fillPath(using:)`](cgcontext/fillpath(using_)~fdc08a.md) — Paints the area within the current path, as determined by the specified fill rule.
- [`strokePath()`](cgcontext/strokepath().md) — Paints a line along the current path.

### Drawing Shapes

- [`clear(_:)`](cgcontext/clear(__)~eda919.md) — Paints a transparent rectangle.
- [`fill(_:)`](cgcontext/fill(__)-7a0rk~fb2913.md) — Paints the area contained within the provided rectangle, using the fill color in the current graphics state.
- [`fill(_:)`](cgcontext/fill(__)-6jc4y~7831bb.md) — Paints the areas contained within the provided rectangles, using the fill color in the current graphics state.
- [`fillEllipse(in:)`](cgcontext/fillellipse(in_)~a3cbcc.md) — Paints the area of the ellipse that fits inside the provided rectangle, using the fill color in the current graphics state.
- [`stroke(_:)`](cgcontext/stroke(__)~844297.md) — Paints a rectangular path.
- [`stroke(_:width:)`](cgcontext/stroke(__width_)~6f17b2.md) — Paints a rectangular path, using the specified line width.
- [`strokeEllipse(in:)`](cgcontext/strokeellipse(in_)~a5329e.md) — Strokes an ellipse that fits inside the specified rectangle.
- [`strokeLineSegments(between:)`](cgcontext/strokelinesegments(between_)~01c53f.md) — Strokes a sequence of line segments.

### Drawing Images and PDF Content

- [`draw(_:in:byTiling:)`](cgcontext/draw(__in_bytiling_)~7e6be9.md) — Draws an image in the specified area.
- [`drawPDFPage(_:)`](cgcontext/drawpdfpage(__)~3df88b.md) — Draws the content of a PDF page into the current graphics context.
- [`interpolationQuality`](cgcontext/interpolationquality.md) — Returns the current level of interpolation quality for a graphics context.
- [`CGInterpolationQuality`](cginterpolationquality.md) — Levels of interpolation quality for rendering an image.

### Drawing Gradients and Shadings

- [`drawLinearGradient(_:start:end:options:)`](cgcontext/drawlineargradient(__start_end_options_)~f88ccc.md) — Paints a gradient fill that varies along the line defined by the provided starting and ending points.
- [`drawRadialGradient(_:startCenter:startRadius:endCenter:endRadius:options:)`](cgcontext/drawradialgradient(__startcenter_startradius_endcenter_endradius_options_)~23c853.md) — Paints a gradient fill that varies along the area defined by the provided starting and ending circles.
- [`CGGradientDrawingOptions`](cggradientdrawingoptions.md) — Drawing locations for gradients.
- [`drawShading(_:)`](cgcontext/drawshading(__)~46ee00.md) — Fills the clipping path of a context with the specified shading.

### Drawing Text

- [`textMatrix`](cgcontext/textmatrix.md) — Returns the current text matrix.
- [`textPosition`](cgcontext/textposition.md)
- [`selectFont(name:size:textEncoding:)`](cgcontext/selectfont(name_size_textencoding_)~b769b4.md) — Sets the font and font size in a graphics context. *(deprecated)*
- [`setCharacterSpacing(_:)`](cgcontext/setcharacterspacing(__)~754f68.md) — Sets the current character spacing.
- [`setFont(_:)`](cgcontext/setfont(__)~e793cc.md) — Sets the platform font in a graphics context.
- [`setFontSize(_:)`](cgcontext/setfontsize(__)~1b5224.md) — Sets the current font size.
- [`setTextDrawingMode(_:)`](cgcontext/settextdrawingmode(__)~4c4ffc.md) — Sets the current text drawing mode.
- [`setAllowsFontSmoothing(_:)`](cgcontext/setallowsfontsmoothing(__)~0a4c80.md) — Sets whether or not to allow font smoothing for a graphics context.
- [`setAllowsFontSubpixelPositioning(_:)`](cgcontext/setallowsfontsubpixelpositioning(__)~f63660.md) — Sets whether or not to allow subpixel positioning for a graphics context.
- [`setAllowsFontSubpixelQuantization(_:)`](cgcontext/setallowsfontsubpixelquantization(__)~fb6006.md) — Sets whether or not to allow subpixel quantization for a graphics context.
- [`setShouldSmoothFonts(_:)`](cgcontext/setshouldsmoothfonts(__)~a09bfa.md) — Enables or disables font smoothing in a graphics context.
- [`setShouldSubpixelPositionFonts(_:)`](cgcontext/setshouldsubpixelpositionfonts(__)~6fb908.md) — Enables or disables subpixel positioning in a graphics context.
- [`setShouldSubpixelQuantizeFonts(_:)`](cgcontext/setshouldsubpixelquantizefonts(__)~6f86a2.md) — Enables or disables subpixel quantization in a graphics context.
- [`showGlyphs(g:count:)`](cgcontext/showglyphs(g_count_)~7b5309.md) — Displays an array of glyphs at the current text position. *(deprecated)*
- [`showGlyphs(_:at:)`](cgcontext/showglyphs(__at_)~1d822a.md) — Draws a set of glyphs at a set of corresponding positions.
- [`showGlyphsAtPoint(x:y:glyphs:count:)`](cgcontext/showglyphsatpoint(x_y_glyphs_count_)~cdd71c.md) — Displays an array of glyphs at a position you specify. *(deprecated)*
- [`showGlyphsWithAdvances(glyphs:advances:count:)`](cgcontext/showglyphswithadvances(glyphs_advances_count_)~8bf0af.md) — Draws an array of glyphs with varying offsets. *(deprecated)*
- [`showText(string:length:)`](cgcontext/showtext(string_length_)~c52948.md) — Displays a character array at the current text position, a point specified by the current text matrix. *(deprecated)*
- [`showTextAtPoint(x:y:string:length:)`](cgcontext/showtextatpoint(x_y_string_length_)~9eb5fa.md) — Displays a character string at a position you specify. *(deprecated)*
- [`CGTextDrawingMode`](cgtextdrawingmode.md) — Modes for rendering text.

### Drawing Core Graphics Layers

- [`draw(_:at:)`](cgcontext/draw(__at_)~6d4c92.md) — Draws the contents of a layer object at the specified point.
- [`draw(_:in:)`](cgcontext/draw(__in_)~38d64b.md) — Draws the contents of a layer object into the specified rectangle.

### Setting Fill, Stroke, and Shadow Colors

- [`setFillColor(_:)`](cgcontext/setfillcolor(__)-8lhn8~a9ea39.md) — Sets the current fill color in a graphics context, using a CGColor.
- [`setFillColor(_:)`](cgcontext/setfillcolor(__)-756dy~8ee393.md) — Sets the current fill color.
- [`setFillColor(cyan:magenta:yellow:black:alpha:)`](cgcontext/setfillcolor(cyan_magenta_yellow_black_alpha_)~e5005a.md) — Sets the current fill color to a value in the DeviceCMYK color space.
- [`setFillColor(gray:alpha:)`](cgcontext/setfillcolor(gray_alpha_)~61a553.md) — Sets the current fill color to a value in the DeviceGray color space.
- [`setFillColor(red:green:blue:alpha:)`](cgcontext/setfillcolor(red_green_blue_alpha_)~e28709.md) — Sets the current fill color to a value in the DeviceRGB color space.
- [`setFillColorSpace(_:)`](cgcontext/setfillcolorspace(__)~634a4b.md) — Sets the fill color space in a graphics context.
- [`setShadow(offset:blur:)`](cgcontext/setshadow(offset_blur_)~9da2c8.md) — Enables shadowing in a graphics context.
- [`setShadow(offset:blur:color:)`](cgcontext/setshadow(offset_blur_color_)~643fe7.md) — Enables shadowing with color a graphics context.
- [`setStrokeColor(_:)`](cgcontext/setstrokecolor(__)-1sskg~c92b53.md) — Sets the current stroke color in a context, using a CGColor.
- [`setStrokeColor(_:)`](cgcontext/setstrokecolor(__)-4pd8p~ac6646.md) — Sets the current stroke color.
- [`setStrokeColor(cyan:magenta:yellow:black:alpha:)`](cgcontext/setstrokecolor(cyan_magenta_yellow_black_alpha_)~f3c3b4.md) — Sets the current stroke color to a value in the DeviceCMYK color space.
- [`setStrokeColor(gray:alpha:)`](cgcontext/setstrokecolor(gray_alpha_)~3f3e2f.md) — Sets the current stroke color to a value in the DeviceGray color space.
- [`setStrokeColor(red:green:blue:alpha:)`](cgcontext/setstrokecolor(red_green_blue_alpha_)~638887.md) — Sets the current stroke color to a value in the DeviceRGB color space.
- [`setStrokeColorSpace(_:)`](cgcontext/setstrokecolorspace(__)~bf5fc4.md) — Sets the stroke color space in a graphics context.
- [`setStrokePattern(_:colorComponents:)`](cgcontext/setstrokepattern(__colorcomponents_)~fbacc8.md) — Sets the stroke pattern in the specified graphics context.
- [`setAlpha(_:)`](cgcontext/setalpha(__)~74b9d8.md) — Sets the opacity level for objects drawn in a graphics context.

### Working with the Current Clipping Path

- [`clip(using:)`](cgcontext/clip(using_)~38d95c.md) — Modifies the current clipping path.
- [`clip(to:)`](cgcontext/clip(to_)-7cbwq~53a96e.md) — Sets the clipping path to the intersection of the current clipping path with the area defined by the specified rectangle.
- [`clip(to:)`](cgcontext/clip(to_)-2eg0~645da6.md) — Sets the clipping path to the intersection of the current clipping path with the region defined by an array of rectangles.
- [`clip(to:mask:)`](cgcontext/clip(to_mask_)~d98eb3.md) — Maps a mask into the specified rectangle and intersects it with the current clipping area of the graphics context.
- [`boundingBoxOfClipPath`](cgcontext/boundingboxofclippath.md) — Returns the bounding box of a clipping path.

### Working with Transparency Layers

- [`beginTransparencyLayer(in:auxiliaryInfo:)`](cgcontext/begintransparencylayer(in_auxiliaryinfo_)~32ed64.md) — Begins a transparency layer whose contents are bounded by the specified rectangle.
- [`beginTransparencyLayer(auxiliaryInfo:)`](cgcontext/begintransparencylayer(auxiliaryinfo_)~27dbf3.md) — Begins a transparency layer.
- [`endTransparencyLayer()`](cgcontext/endtransparencylayer().md) — Ends a transparency layer.

### Working with the Current Transformation Matrix

- [`ctm`](cgcontext/ctm.md) — Returns the current transformation matrix.
- [`rotate(by:)`](cgcontext/rotate(by_)~f161d3.md) — Rotates the user coordinate system in a context.
- [`scaleBy(x:y:)`](cgcontext/scaleby(x_y_)~8f54ab.md) — Changes the scale of the user coordinate system in a context.
- [`translateBy(x:y:)`](cgcontext/translateby(x_y_)~fc6865.md) — Changes the origin of the user coordinate system in a context.
- [`concatenate(_:)`](cgcontext/concatenate(__)~f31644.md) — Transforms the user coordinate system in a context using a specified matrix.

### Setting Path Drawing Options

- [`setAllowsAntialiasing(_:)`](cgcontext/setallowsantialiasing(__)~318633.md) — Sets whether or not to allow antialiasing for a graphics context.
- [`setFlatness(_:)`](cgcontext/setflatness(__)~a3a8a5.md) — Sets the accuracy of curved paths in a graphics context.
- [`setLineCap(_:)`](cgcontext/setlinecap(__)~e555ee.md) — Sets the style for the endpoints of lines drawn in a graphics context.
- [`setLineDash(phase:lengths:)`](cgcontext/setlinedash(phase_lengths_)~41c0eb.md) — Sets the pattern for drawing dashed lines.
- [`setLineJoin(_:)`](cgcontext/setlinejoin(__)~79315a.md) — Sets the style for the joins of connected lines in a graphics context.
- [`setLineWidth(_:)`](cgcontext/setlinewidth(__)~f0ba5f.md) — Sets the line width for a graphics context.
- [`setMiterLimit(_:)`](cgcontext/setmiterlimit(__)~ef038d.md) — Sets the miter limit for the joins of connected lines in a graphics context.
- [`setPatternPhase(_:)`](cgcontext/setpatternphase(__)~53259e.md) — Sets the pattern phase of a context.
- [`setFillPattern(_:colorComponents:)`](cgcontext/setfillpattern(__colorcomponents_)~47533a.md) — Sets the fill pattern in the specified graphics context.
- [`setShouldAntialias(_:)`](cgcontext/setshouldantialias(__)~617ce1.md) — Sets antialiasing on or off for a graphics context.

### Saving and Restoring Graphics State

- [`saveGState()`](cgcontext/savegstate().md) — Pushes a copy of the current graphics state onto the graphics state stack for the context.
- [`restoreGState()`](cgcontext/restoregstate().md) — Sets the current graphics state to the state most recently saved.

### Managing a Graphics Context

- [`flush()`](cgcontext/flush().md) — Forces all pending drawing operations in a window context to be rendered immediately to the destination device.
- [`synchronize()`](cgcontext/synchronize().md) — Marks a window context for update.
- [`setBlendMode(_:)`](cgcontext/setblendmode(__)~634c56.md) — Sets how sample values are composited by a graphics context.
- [`CGBlendMode`](cgblendmode.md) — Compositing operations for images.
- [`setRenderingIntent(_:)`](cgcontext/setrenderingintent(__)~33c1b0.md) — Sets the rendering intent in the current graphics state.

### Managing a Bitmap Graphics Context

- [`bitmapInfo`](cgcontext/bitmapinfo.md) — Obtains the bitmap information associated with a bitmap graphics context.
- [`alphaInfo`](cgcontext/alphainfo.md) — Returns the alpha information associated with the context, which indicates how a bitmap context handles the alpha component.
- [`bitsPerComponent`](cgcontext/bitspercomponent.md) — Returns the bits per component of a bitmap context.
- [`bitsPerPixel`](cgcontext/bitsperpixel.md) — Returns the bits per pixel of a bitmap context.
- [`bytesPerRow`](cgcontext/bytesperrow.md) — Returns the bytes per row of a bitmap context.
- [`colorSpace`](cgcontext/colorspace.md) — Returns the color space of a bitmap context.
- [`data`](cgcontext/data.md) — Returns a pointer to the image data associated with a bitmap context.
- [`height`](cgcontext/height.md) — Returns the height in pixels of a bitmap context.
- [`width`](cgcontext/width.md) — Returns the width in pixels of a bitmap context.
- [`makeImage()`](cgcontext/makeimage().md) — Creates and returns a CGImage from the pixel data in a bitmap graphics context.

### Managing a PDF Graphics Context

- [`beginPDFPage(_:)`](cgcontext/beginpdfpage(__)~75ec60.md) — Begins a new page in a PDF graphics context.
- [`endPDFPage()`](cgcontext/endpdfpage().md) — Ends the current page in the PDF graphics context.
- [`addDestination(_:at:)`](cgcontext/adddestination(__at_)~f9131b.md) — Sets a destination to jump to when a point in the current page of a PDF graphics context is clicked.
- [`setDestination(_:for:)`](cgcontext/setdestination(__for_)~6ac039.md) — Sets a destination to jump to when a rectangle in the current PDF page is clicked.
- [`setURL(_:for:)`](cgcontext/seturl(__for_)~4986cd.md) — Sets the URL associated with a rectangle in a PDF graphics context.
- [`addDocumentMetadata(_:)`](cgcontext/adddocumentmetadata(__)~533053.md) — Associates custom metadata with the PDF document.
- [`closePDF()`](cgcontext/closepdf().md) — Closes a PDF document.

### Managing a Page-Based Graphics Context

- [`beginPage(mediaBox:)`](cgcontext/beginpage(mediabox_)~2d4c4c.md) — Starts a new page in a page-based graphics context.
- [`endPage()`](cgcontext/endpage().md) — Ends the current page in a page-based graphics context.

### Working with Core Foundation Types

- [`typeID`](cgcontext/typeid.md) — Returns the type identifier for a graphics context.

### Constants

- [`CGPathFillRule`](cgpathfillrule.md) — Rules for determining which regions are interior to a path, used by the [`fillPath(using:)`](cgcontext/fillpath(using_)~fdc08a.md) and [`clip(using:)`](cgcontext/clip(using_)~38d95c.md) methods.
- [`CGTextEncoding`](cgtextencoding.md) — Text encodings for fonts.

### Instance Methods

- [`draw(_:in:by:options:)`](cgcontext/draw(__in_by_options_)~571809.md)
- [`resetClip()`](cgcontext/resetclip().md)
- [`setEDRTargetHeadroom(_:)`](cgcontext/setedrtargetheadroom(__)~c05d0a.md)
- [`addStructureTreeRootChild(_:)`](cgcontext/addstructuretreerootchild(__)~0d46e7.md)
- [`beginMarkedContentSequence(_:)`](cgcontext/beginmarkedcontentsequence(__)~552e18.md)
- [`beginNonStructuralMarkedContentSequence(_:)`](cgcontext/beginnonstructuralmarkedcontentsequence(__)~c7ea4e.md)
- [`beginObjectReference()`](cgcontext/beginobjectreference().md)
- [`endMarkedContentSequence()`](cgcontext/endmarkedcontentsequence().md)
- [`endObjectReference()`](cgcontext/endobjectreference().md)
- [`synchronizeAttributes()`](cgcontext/synchronizeattributes().md)

### Structures

- [`CGContext.AuxiliaryInfo`](cgcontext/auxiliaryinfo.md)

### Initializers

- [`init(data:width:height:bitsPerComponent:bytesPerRow:space:bitmapInfo:)`](cgcontext/init(data_width_height_bitspercomponent_bytesperrow_space_bitmapinfo_)-10b3i~d2f501.md)
- [`init(data:width:height:bitsPerComponent:bytesPerRow:space:bitmapInfo:)`](cgcontext/init(data_width_height_bitspercomponent_bytesperrow_space_bitmapinfo_)-4fkaf~daeca3.md) *(deprecated)*
- [`init(data:width:height:bitsPerComponent:bytesPerRow:space:bitmapInfo:releaseCallback:releaseInfo:)`](cgcontext/init(data_width_height_bitspercomponent_bytesperrow_space_bitmapinfo_releasecallback_releaseinfo_)-4yzt5~22efc3.md)
- [`init(data:width:height:bitsPerComponent:bytesPerRow:space:bitmapInfo:releaseCallback:releaseInfo:)`](cgcontext/init(data_width_height_bitspercomponent_bytesperrow_space_bitmapinfo_releasecallback_releaseinfo_)-71ea9~01fc2f.md) *(deprecated)*

### Instance Properties

- [`contentToneMappingInfo`](cgcontext/contenttonemappinginfo.md)

## Relationships

### Conforms To

- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Related Documentation

- [Quartz 2D Programming Guide](https://developer.apple.com/library/archive/documentation/GraphicsImaging/Conceptual/drawingwithquartz2d/Introduction/Introduction.html#//apple_ref/doc/uid/TP30001066)

### 2D Drawing

- [`CGImage`](cgimage.md) — A bitmap image or image mask.
- [`CGPath`](cgpath.md) — An immutable graphics path: a mathematical description of shapes or lines to be drawn in a graphics context.
- [`CGMutablePath`](cgmutablepath.md) — A mutable graphics path: a mathematical description of shapes or lines to be drawn in a graphics context.
- [`CGLayer`](cglayer.md) — An offscreen context for reusing content drawn with Core Graphics.
